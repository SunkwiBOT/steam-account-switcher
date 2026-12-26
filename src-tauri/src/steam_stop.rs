use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use steam_core::processes::{StopOrder, StopWatch};
use steam_kit::desktop::window;
use tauri::{AppHandle, Emitter};

// ! Steam closes within a few seconds when it has nothing to send: only a longer wait needs an explanation.
const EXPLAINED_AFTER: Duration = Duration::from_secs(10);

#[derive(Clone, Default)]
pub struct StopAnswer(Arc<Mutex<StopOrder>>);

impl StopAnswer {
    pub fn set(&self, order: StopOrder) {
        *self.0.lock().unwrap_or_else(|error| error.into_inner()) = order;
    }

    fn get(&self) -> StopOrder {
        *self.0.lock().unwrap_or_else(|error| error.into_inner())
    }
}

pub struct SteamStop {
    answer: StopAnswer,
    explained: AtomicBool,
    explain: Box<dyn Fn(bool) + Send>,
}

impl SteamStop {
    pub fn new(app: &AppHandle, answer: StopAnswer) -> Self {
        let app = app.clone();
        Self::explained_by(answer, move |closing| {
            let _ = app.emit("steam-closing", closing);

            // ! The window may be hidden in the tray, and the explanation asks for an answer.
            if closing {
                let shown = app.clone();
                let _ = app.run_on_main_thread(move || window::show_main_window(&shown));
            }
        })
    }

    pub(crate) fn explained_by(
        answer: StopAnswer,
        explain: impl Fn(bool) + Send + 'static,
    ) -> Self {
        Self {
            answer,
            explained: AtomicBool::new(false),
            explain: Box::new(explain),
        }
    }
}

impl StopWatch for SteamStop {
    fn order(&self, waited: Duration) -> StopOrder {
        if waited >= EXPLAINED_AFTER && !self.explained.swap(true, Ordering::Relaxed) {
            (self.explain)(true);
        }

        self.answer.get()
    }

    fn over(&self) {
        if self.explained.swap(false, Ordering::Relaxed) {
            (self.explain)(false);
        }
    }
}
