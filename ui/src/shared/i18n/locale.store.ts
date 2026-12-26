import { createLocale } from '@sunkwi/steam-kit/stores/locale.store';

import { setLocale } from '$paraglide/runtime.js';

export const {
  applyLanguage,
  currentLocale,
  currentPreference,
  useLanguagePreference,
  useLocale,
} = createLocale(setLocale);
