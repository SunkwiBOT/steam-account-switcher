import { askConfirm } from '@sunkwi/steam-kit/stores/confirm.store';
import { TriangleAlert } from 'lucide-react';

import { request } from '$api/commands';
import { t } from '$i18n/i18n';

import { isTrackingEnabled } from './playtime.queries';
import { closeReport } from './report.store';

export const clearPlaytime = (): void => askConfirm({
  action: async () => {
    await request('clear_playtime_data', undefined, {
      success: {
        title: t.playtime_clear_success(),
      },
    });
    closeReport();

    return true;
  },
  busyLabel: t.playtime_clear_pending,
  confirmLabel: t.playtime_clear_action,
  danger: true,
  icon: TriangleAlert,
  text: isTrackingEnabled() ? t.playtime_clear_tracking_confirm : t.playtime_clear_paused_confirm,
  title: t.playtime_clear_title,
});
