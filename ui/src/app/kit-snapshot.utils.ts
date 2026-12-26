import type {
  KitAccountType,
  KitFolderType,
  KitSnapshotType,
} from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { remember } from '@sunkwi/steam-kit/utils/remember.utils';

import type { SnapshotType } from '$api/snapshot.queries';
import type { AccountDto } from '$bindings/AccountDto';
import type { FolderDto } from '$bindings/FolderDto';
import { isNameHidden } from '$features/accounts/account-visibility.utils';
import { t } from '$i18n/i18n';
import { currentLocale } from '$i18n/locale.store';

type AccountsType = readonly AccountDto[];

const kitAccount = (masked: boolean) => remember((account: AccountDto): KitAccountType => ({
  ...account,
  has_session: account.has_authenticator_session,
  hidden: isNameHidden(account, masked) ? t.common_hidden_value : undefined,
}));

const kitAccounts = (masked: boolean): ((accounts: AccountsType) => readonly KitAccountType[]) => {
  const translate = kitAccount(masked);

  return remember((accounts: AccountsType) => accounts.map((account) => translate(account)));
};

const maskedAccounts = kitAccounts(true);

const shownAccounts = kitAccounts(false);

const kitFolders = (): ((folders: readonly FolderDto[]) => readonly KitFolderType[]) => remember(
  (folders: readonly FolderDto[]) => folders.map((folder) => folder.system
    ? {
        ...folder,
        name: t.guard_saved_folder(),
      }
    : folder),
);

const translateSnapshot = () => {
  const foldersOf = kitFolders();

  return remember(({
    accounts,
    folders,
    masked,
    steam_ids_visible: visible,
    vault,
    vault_locks_at: locksAt,
  }: SnapshotType): KitSnapshotType => ({
    accounts: masked ? maskedAccounts(accounts) : shownAccounts(accounts),
    folders: foldersOf(folders),
    masked,
    steam_ids_visible: visible,
    vault,
    vault_locks_at: locksAt,
  }));
};

const byLocale = new Map<string, ReturnType<typeof translateSnapshot>>();

export const kitSnapshot = (snapshot: SnapshotType): KitSnapshotType => {
  const locale = currentLocale();
  const translate = byLocale.get(locale) ?? translateSnapshot();

  byLocale.set(locale, translate);

  return translate(snapshot);
};
