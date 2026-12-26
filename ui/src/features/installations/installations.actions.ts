import { ToastKind } from '@sunkwi/steam-kit/constants/toasts.constants';
import { askConfirm } from '@sunkwi/steam-kit/stores/confirm.store';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { toast } from '@sunkwi/steam-kit/utils/toasts.utils';
import { Trash2 } from 'lucide-react';

import { request, run } from '$api/commands';
import type { InstallationSettingDto } from '$bindings/InstallationSettingDto';
import { t } from '$i18n/i18n';

import { installationLabel } from './installations.utils';

export const addInstallation = async (path: string): Promise<boolean> => {
  const snapshot = await run('add_custom_installation', {
    path,
  });

  if (snapshot) {
    toast(ToastKind.SUCCESS, t.installation_add_success());
  }

  return snapshot !== null;
};

export const removeInstallation = (entry: InstallationSettingDto): void => {
  const installation = installationLabel(entry);

  askConfirm({
    action: async () => {
      await request('remove_custom_installation', {
        root: entry.root,
      }, {
        success: {
          description: rich(t.installation_remove_success, {
            installation,
          }),
          title: t.toast_installation_removed_title(),
        },
      });

      return true;
    },
    busyLabel: t.installation_remove_pending,
    confirmLabel: t.common_remove,
    danger: true,
    icon: Trash2,
    text: () => rich(t.installation_remove_confirm, {
      installation,
    }),
    title: t.installation_remove_title,
  });
};
