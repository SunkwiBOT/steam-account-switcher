import type { Language } from '@sunkwi/steam-kit/constants/language.constants';
import { createSettingsDraft } from '@sunkwi/steam-kit/features/settings/settings-draft.utils';
import { saveAutostart, useStartupStore } from '@sunkwi/steam-kit/features/settings/startup.store';
import type { VaultLockSettingType } from '@sunkwi/steam-kit/features/vault/vault.types';

import { run } from '$api/commands';
import {
  currentSnapshot,
  type SnapshotType,
  useSnapshot,
} from '$api/snapshot.queries';
import { checkForUpdateOnSchedule } from '$features/updates/update-schedule.utils';
import { currentPreference, useLanguagePreference } from '$i18n/locale.store';

import type { AppSettingsType } from './settings.types';

type SavedPartsType = Pick<SnapshotType, 'masked' | 'settings' | 'steam_ids_visible'>;

type SavedSourceType = {
  autostart: boolean | undefined;
  language: Language;
  snapshot: SavedPartsType | undefined;
};

const savedSettings = ({
  autostart,
  language,
  snapshot,
}: SavedSourceType): Partial<AppSettingsType> => ({
  autostart,
  language,
  ...snapshot && {
    closeToTray: snapshot.settings.close_to_tray,
    masked: snapshot.masked,
    searchScope: snapshot.settings.search_scope,
    showInstallationSelector: snapshot.settings.show_installation_selector,
    steamIdsVisible: snapshot.steam_ids_visible,
    trackingEnabled: snapshot.settings.tracking_enabled,
    updateInterval: snapshot.settings.update_interval,
    vaultLockInterval: snapshot.settings.vault_lock_interval,
  },
});

const readSaved = (): Partial<AppSettingsType> => savedSettings({
  autostart: useStartupStore.getState().autostart?.enabled,
  language: currentPreference(),
  snapshot: currentSnapshot(),
});

const useSaved = (): Partial<AppSettingsType> => {
  const autostart = useStartupStore((store) => store.autostart?.enabled);
  const language = useLanguagePreference();
  const masked = useSnapshot((snapshot) => snapshot.masked);
  const settings = useSnapshot((snapshot) => snapshot.settings);
  const visible = useSnapshot((snapshot) => snapshot.steam_ids_visible);

  return savedSettings({
    autostart,
    language,
    snapshot: settings && {
      masked: masked === true,
      settings,
      steam_ids_visible: visible !== false,
    },
  });
};

const saveUpdateInterval = async (interval: AppSettingsType['updateInterval']): Promise<boolean> => {
  const snapshot = await run('set_update_interval', {
    interval,
  });

  if (snapshot) {
    void checkForUpdateOnSchedule(false);
  }

  return snapshot !== null;
};

export const {
  cancelSettings,
  editSetting,
  saveSettings,
  useSetting,
  useSettingsState,
} = createSettingsDraft<AppSettingsType>({
  readSaved,
  savers: {
    autostart: saveAutostart,
    closeToTray: async (closeToTray) => await run('set_close_to_tray', {
      closeToTray,
    }) !== null,
    language: async (language) => await run('set_language', {
      language,
    }) !== null,
    masked: async (masked) => await run('set_masked', {
      masked,
    }) !== null,
    searchScope: async (scope) => await run('set_search_scope', {
      scope,
    }) !== null,
    showInstallationSelector: async (shown) => await run('set_installation_selector_shown', {
      shown,
    }) !== null,
    steamIdsVisible: async (visible) => await run('set_steam_ids_visible', {
      visible,
    }) !== null,
    trackingEnabled: async (enabled) => await run('set_tracking_enabled', {
      enabled,
    }) !== null,
    updateInterval: saveUpdateInterval,
    vaultLockInterval: async (interval) => await run('set_vault_lock_interval', {
      interval,
    }) !== null,
  },
  useSaved,
});

export const useVaultLockSetting = (): VaultLockSettingType | undefined => {
  const {
    saving,
  } = useSettingsState();
  const value = useSetting('vaultLockInterval');

  return value && {
    countdownBeside: true,
    onChange: (interval) => editSetting('vaultLockInterval', interval),
    saving,
    value,
  };
};
