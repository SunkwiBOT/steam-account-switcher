import { createAppInfo } from '@sunkwi/steam-kit/api/app-info.utils';

import type { AppInfoDto } from '$bindings/AppInfoDto';
import { APP_NAME } from '$constants/app.constants';

import { invoke } from './transport';

export const {
  currentAppInfo,
  loadAppInfo,
  useAppInfo,
} = createAppInfo<AppInfoDto>({
  fetch: () => invoke('app_info'),
  unknown: {
    backup_extension: '',
    max_note_bytes: Infinity,
    name: APP_NAME,
    repository: '',
    version: '',
  },
});
