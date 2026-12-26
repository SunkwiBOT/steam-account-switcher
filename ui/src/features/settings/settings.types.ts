import type { Language } from '@sunkwi/steam-kit/constants/language.constants';

import type { SearchScope } from '$bindings/SearchScope';
import type { UpdateInterval } from '$bindings/UpdateInterval';
import type { VaultLockInterval } from '$bindings/VaultLockInterval';

export type AppSettingsType = {
  autostart: boolean;
  closeToTray: boolean;
  language: Language;
  masked: boolean;
  searchScope: SearchScope;
  showInstallationSelector: boolean;
  steamIdsVisible: boolean;
  trackingEnabled: boolean;
  updateInterval: UpdateInterval;
  vaultLockInterval: VaultLockInterval;
};
