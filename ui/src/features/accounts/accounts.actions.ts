import { ToastKind } from '@sunkwi/steam-kit/constants/toasts.constants';
import { forgetUnlessAccepted } from '@sunkwi/steam-kit/features/steam-guard/guard-account.actions';
import { currentVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import { openVaultDialog } from '@sunkwi/steam-kit/features/vault/vault.store';
import { askConfirm, CONFIRM_DIALOG } from '@sunkwi/steam-kit/stores/confirm.store';
import { isDialogOpen } from '@sunkwi/steam-kit/stores/dialogs.store';
import type { KitAccountType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { accountById as kitAccountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { toast } from '@sunkwi/steam-kit/utils/toasts.utils';
import { Trash2, UserPlus } from 'lucide-react';

import { request } from '$api/commands';
import {
  accountById,
  applySnapshot,
  currentSnapshot,
  type SnapshotType,
} from '$api/snapshot.queries';
import { invoke } from '$api/transport';
import { selectedRoot } from '$features/installations/installations.utils';
import { t } from '$i18n/i18n';
import { isBusy, whileBusy } from '$layout/busy.store';

import { closeAccountDetails, useAccountsStore } from './accounts.store';

export const isAsking = (): boolean => isBusy() || isDialogOpen(CONFIRM_DIALOG);

// ! The accounts of another installation were there before:
// only what a refresh finds in the same one is new.
const announceNewAccounts = (previous: SnapshotType | undefined): void => {
  const snapshot = currentSnapshot();

  if (!previous?.accounts.length || !snapshot || selectedRoot(previous) !== selectedRoot(snapshot)) {
    return;
  }

  const known = new Set(previous.accounts.map((account) => account.steam_id));

  if (snapshot.accounts.some((account) => !known.has(account.steam_id))) {
    toast(ToastKind.SUCCESS, t.accounts_refresh_success());
  }
};

export const syncSnapshot = async (command: 'refresh' | 'snapshot'): Promise<void> => {
  const snapshot = await invoke(command);
  // ! Read after the answer: what another command applied meanwhile was already announced.
  const previous = currentSnapshot();

  applySnapshot(snapshot);
  announceNewAccounts(previous);
};

export const addAccount = (): void => {
  if (isAsking()) {
    return;
  }

  askConfirm({
    action: async () => {
      await whileBusy(t.account_add_pending(), () => request('add_steam_account', undefined, {
        success: {
          title: t.account_add_success(),
        },
      }));

      return true;
    },
    busyLabel: t.account_add_pending,
    confirmLabel: t.account_add_action,
    danger: false,
    icon: UserPlus,
    text: t.account_add_description,
    title: t.account_add_title,
  });
};

// ! Its dialog, no longer drawn, would keep the focus and come back with the account.
export const closeLostAccount = (): void => {
  const snapshot = currentSnapshot();
  const {
    openAccountId,
  } = useAccountsStore.getState();

  if (snapshot && openAccountId !== null && !accountById(openAccountId)) {
    closeAccountDetails();
  }
};

const removeSavedAuthenticator = (account: KitAccountType): void => {
  const {
    display_name: name,
    steam_id: steamId,
  } = account;

  askConfirm({
    account,
    action: async ({
      checked,
    }) => {
      if (!checked) {
        return false;
      }

      await forgetUnlessAccepted(account, () => whileBusy(
        t.guard_saved_delete_pending(),
        () => request('forget_saved_account', {
          steamId,
        }, {
          account,
          success: {
            description: rich(t.guard_saved_delete_success, {
              account: name,
            }),
            title: t.toast_guard_saved_removed_title(),
          },
        }),
      ));

      return true;
    },
    busyLabel: t.common_deleting,
    checkbox: {
      label: t.guard_saved_delete_acknowledgement,
      required: true,
    },
    confirmLabel: t.guard_saved_delete,
    danger: true,
    icon: Trash2,
    text: () => rich(t.guard_saved_delete_warning, {
      account: name,
    }),
    title: t.guard_saved_delete,
  });
};

const removeLocalAccount = (account: KitAccountType): void => {
  const {
    display_name: name,
    has_authenticator: keepsAuthenticator,
    steam_id: steamId,
  } = account;

  const about = (
    withAuthenticator: (inputs: {
      account: string;
      folder: string;
    }) => string,
    alone: (inputs: {
      account: string;
    }) => string,
  ) => keepsAuthenticator
    ? rich(withAuthenticator, {
        account: name,
        folder: t.guard_saved_folder(),
      })
    : rich(alone, {
        account: name,
      });

  askConfirm({
    account,
    action: async ({
      checked,
    }) => {
      await whileBusy(t.account_remove_pending(), () => request('remove_account', {
        cleanupUserdata: checked,
        steamId,
      }, {
        account,
        success: {
          description: about(t.account_remove_guard_success, t.account_remove_success),
          title: t.toast_account_removed_title(),
        },
      }));

      return true;
    },
    busyLabel: t.account_remove_pending,
    checkbox: {
      label: t.account_remove_data_checkbox,
      required: false,
    },
    confirmLabel: t.common_remove,
    danger: true,
    icon: Trash2,
    text: () => about(t.account_remove_guard_confirm, t.account_remove_confirm),
    title: t.account_remove_title,
  });
};

export const removeAccount = (steamId: string): void => {
  const account = kitAccountById(steamId);

  if (isAsking() || !account) {
    return;
  }

  closeAccountDetails();

  if (accountById(steamId)?.is_local) {
    removeLocalAccount(account);
  } else if (currentVault().locked) {
    openVaultDialog(() => removeAccount(steamId));
  } else {
    removeSavedAuthenticator(account);
  }
};
