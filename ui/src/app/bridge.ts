import { listenToKitEvents } from '@sunkwi/steam-kit/api/kit-events.utils';
import { loadAutostart } from '@sunkwi/steam-kit/features/settings/startup.store';
import { offerVaultPassword } from '@sunkwi/steam-kit/features/vault/vault.store';
import { followWindow, isWindowIdle } from '@sunkwi/steam-kit/stores/window.store';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { loadAppInfo } from '$api/app-info.queries';
import { run } from '$api/commands';
import {
  changeSnapshot,
  currentSnapshot,
  refetchSnapshot,
  subscribeToSnapshot,
} from '$api/snapshot.queries';
import { invoke, listen } from '$api/transport';
import { UiErrorCode } from '$constants/errors.constants';
import { closeLostAccount, syncSnapshot } from '$features/accounts/accounts.actions';
import { showSteamClosing } from '$features/accounts/steam-closing.store';
import { switchAccount } from '$features/accounts/switch-account.actions';
import { refreshPlaytime } from '$features/playtime/playtime.queries';
import { closeUntrackedReport, refreshReport } from '$features/playtime/report.store';
import { checkForUpdateOnSchedule } from '$features/updates/update-schedule.utils';
import { applyLanguage } from '$i18n/locale.store';
import { quietly } from '$utils/quietly.utils';

const CHECK_INTERVAL_MS = 60 * 1000;

const followLanguage = (): void => {
  const settings = currentSnapshot()?.settings;

  if (settings) {
    applyLanguage(settings.language, settings.resolved_language);
  }
};

const followSnapshot = (): Promise<void> => quietly(() => syncSnapshot('snapshot'));

const setActive = async (active: boolean): Promise<void> => {
  await quietly(() => invoke('set_window_active', {
    active,
  }));

  if (active) {
    await quietly(async () => {
      await syncSnapshot('snapshot');
      await refreshPlaytime();
    });
    await checkForUpdateOnSchedule(false);
  }
};

const followSteam = (running: boolean): void => {
  if (currentSnapshot()?.steam_running !== running) {
    changeSnapshot((snapshot) => ({
      ...snapshot,
      steam_running: running,
    }));
  }
};

const playedAccounts = (): number => (
  currentSnapshot()?.accounts.filter((account) => account.session_count > 0).length ?? 0
);

const followPlaytime = async (recorded: boolean): Promise<void> => {
  if (isWindowIdle()) {
    return;
  }

  await quietly(async () => {
    const played = playedAccounts();

    await refreshPlaytime();

    // ! The stored history is counted by account, in the snapshot alone.
    if (playedAccounts() !== played) {
      await syncSnapshot('snapshot');
    }

    if (recorded) {
      await refreshReport();
    }
  });
};

// ! The window was hidden: Steam may have started or stopped since its last snapshot.
const switchFromTray = async (steamId: string): Promise<void> => {
  await followSnapshot();
  await switchAccount(steamId);
};

const listenToBackend = async (): Promise<() => void> => {
  const stops = await Promise.all([
    listenToKitEvents({
      listen,
    }, () => void followSnapshot()),
    listen('playtime-tick', ({
      payload,
    }) => void followPlaytime(payload)),
    listen('steam-closing', ({
      payload,
    }) => showSteamClosing(payload)),
    listen('steam-keeps-closing', () => sayError(UiErrorCode.STEAM_KEEPS_CLOSING)),
    listen('snapshot-outdated', () => void followSnapshot()),
    listen('steam-running', ({
      payload,
    }) => followSteam(payload)),
    listen('switch-requested', ({
      payload,
    }) => void switchFromTray(payload)),
  ]);

  return () => stops.forEach((stop) => stop());
};

// ! Outside React: the backend is listened to once, whatever is on screen.
export const startBridge = async (): Promise<() => void> => {
  // ! Runs before what shows the snapshot renders again, so no text is drawn in the old language.
  const stopFollowing = subscribeToSnapshot(() => {
    followLanguage();
    closeLostAccount();
    closeUntrackedReport();
  });

  void loadAutostart();

  await Promise.all([
    quietly(loadAppInfo),
    refetchSnapshot().catch(sayError),
  ]);

  const dismissed = currentSnapshot()?.settings.vault_offer_dismissed;

  if (dismissed !== undefined) {
    offerVaultPassword(dismissed);
  }

  const stopListening = await listenToBackend();

  // ! The clock measurement waits for this call: nothing listened to its events before.
  await run('frontend_ready');

  const leave = followWindow((active) => void setActive(active));

  void checkForUpdateOnSchedule(true);

  const timer = setInterval(() => void checkForUpdateOnSchedule(false), CHECK_INTERVAL_MS);

  return () => {
    leave();
    clearInterval(timer);
    stopFollowing();
    stopListening();
  };
};
