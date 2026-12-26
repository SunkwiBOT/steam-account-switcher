import { closeDialog, openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { create } from 'zustand';

import { DialogId } from '$constants/dialogs.constants';

type AccountsStoreType = {
  openAccountId: string | null;
  search: string;
};

export const useAccountsStore = create<AccountsStoreType>(() => ({
  openAccountId: null,
  search: '',
}));

const {
  setState,
} = useAccountsStore;

export const searchAccounts = (search: string): void => setState({
  search,
});

export const openAccountDetails = (openAccountId: string): void => {
  setState({
    openAccountId,
  });
  openDialog(DialogId.ACCOUNT_DETAILS);
};

export const closeAccountDetails = (): void => {
  closeDialog(DialogId.ACCOUNT_DETAILS);
  setState({
    openAccountId: null,
  });
};
