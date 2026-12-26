use std::sync::{MutexGuard, PoisonError};
use std::time::Duration;

use steam_kit::authenticator::{Authenticator, ClockMark, VaultStatus};
use steam_kit::logging;

use super::{AppState, Inner};

impl Inner {
    pub fn vault_lock_in_seconds(&self) -> Option<u64> {
        let interval = self.settings.data().vault_lock_interval.seconds()?;

        Some(interval.saturating_sub(self.unlocked_at?.elapsed().as_secs()))
    }

    pub fn vault_lock_overdue(&self) -> Option<Duration> {
        let interval = self.settings.data().vault_lock_interval.seconds()?;

        self.unlocked_at?
            .elapsed()
            .checked_sub(Duration::from_secs(interval))
    }
}

impl AppState {
    pub fn authenticator(&self) -> MutexGuard<'_, Authenticator> {
        self.authenticator
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn note_vault_status(&self, status: &VaultStatus) {
        let mut inner = self.lock();
        // ! A vault that was open already keeps its time: a new password does not hold off the lock.
        inner.unlocked_at = (status.encrypted && !status.locked)
            .then(|| inner.unlocked_at.unwrap_or_else(ClockMark::now));
        inner.lock_refusal = None;
    }

    pub(super) fn read_vault_again(&self) -> bool {
        let mut authenticator = self.authenticator();
        let before = authenticator.status().error;
        if before.is_none() {
            return false;
        }
        authenticator.read_again_if_unread();
        authenticator.status().error != before
    }

    pub fn lock_vault_if_due(&self) -> bool {
        let Some(overdue) = self.lock().vault_lock_overdue() else {
            return false;
        };
        let locked = {
            let mut authenticator = self.authenticator();
            authenticator
                .lock_automatically(overdue)
                .map(|()| authenticator.status())
        };

        match locked {
            Ok(status) => {
                self.note_vault_status(&status);
                logging::write("action=lock_vault status=locked reason=interval_elapsed");
                true
            }
            Err(error) => {
                let refusal = Some(error.code());
                let known = std::mem::replace(&mut self.lock().lock_refusal, refusal);
                if known != refusal {
                    logging::auth_error("lock_vault", &error);
                }
                false
            }
        }
    }
}
