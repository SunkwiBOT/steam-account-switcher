import { ToastLook } from '@sunkwi/steam-kit/constants/toasts.constants';
import { openSettings } from '@sunkwi/steam-kit/features/settings/settings.store';
import { provideKitHost } from '@sunkwi/steam-kit/host/host';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { currentAppInfo } from '$api/app-info.queries';
import { request, run } from '$api/commands';
import {
  accountById,
  applySnapshot,
  currentSnapshot,
  isSnapshot,
  subscribeToSnapshot,
} from '$api/snapshot.queries';
import { invoke } from '$api/transport';
import { SettingsSection } from '$features/settings/settings.constants';
import { t } from '$i18n/i18n';
import { currentLocale } from '$i18n/locale.store';
import { errorMessage, resolveErrorCode } from '$utils/errors.utils';

import { kitSnapshot } from './kit-snapshot.utils';

const ERROR_TOAST_MS = 4200;

const openLink = async (url: string): Promise<void> => {
  try {
    await invoke('open_web_link', {
      url,
    });
  } catch (e: unknown) {
    sayError(e);
  }
};

export const connectKit = (): void => provideKitHost({
  backupExtension: () => currentAppInfo().backup_extension,
  commands: {
    request,
    run,
  },
  copyText: async (text) => {
    await invoke('clipboard_write_text', {
      text: await text,
    });
  },
  errorMessage,
  filePicker: null,
  guard: {
    newAccount: null,
    signInNamesAccount: true,
    startOver: {
      canStartOver: (steamId) => accountById(steamId)?.is_local === true,
      forget: (steamId) => request('forget_saved_account', {
        steamId,
      }),
      texts: {
        action: t.guard_pending_restart_action,
        description: t.guard_pending_restart_description,
        pending: t.guard_pending_restart_pending,
        title: t.guard_pending_restart_title,
      },
    },
  },
  locale: currentLocale,
  openLink,
  openVaultSettings: () => openSettings(SettingsSection.VAULT),
  policy: {
    localFolders: true,
    protectedBackupText: null,
    requiredPassword: null,
  },
  resolveErrorCode,
  snapshot: {
    apply: (value) => {
      if (isSnapshot(value)) {
        applySnapshot(value);
      }
    },
    read: () => {
      const snapshot = currentSnapshot();

      return snapshot && kitSnapshot(snapshot);
    },
    subscribe: subscribeToSnapshot,
  },
  startup: {
    isTrayShown: () => invoke('tray_shown'),
    readAutostart: () => invoke('autostart_status'),
    setAutostart: (enabled) => invoke('set_autostart', {
      enabled,
    }),
  },
  texts: {
    ...t,
    action_failed_title: t.toast_error_title,
    backup_exported_title: t.toast_backup_export_title,
    backup_imported_title: t.toast_backup_import_title,
    clipboard_copied: t.toast_copied_title,
    clock_drift_title: t.toast_clock_drift_title,
    folder_created_title: t.toast_folder_created_title,
    folder_deleted_title: t.toast_folder_deleted_title,
    folder_moved_title: t.toast_folder_moved_title,
    folder_renamed_title: t.toast_folder_renamed_title,
    guard_sign_in_again: t.guard_confirmations_sign_in,
    guard_sign_in_success: t.guard_confirmations_sign_in_success,
  },
  toasts: {
    errorDurationMs: ERROR_TOAST_MS,
    look: ToastLook.NEUTRAL,
  },
});
