import FormError from '@sunkwi/steam-kit/components/FormError';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { filterAccounts } from '@sunkwi/steam-kit/features/accounts/account-search.utils';
import LeaveFolderCard from '@sunkwi/steam-kit/features/folders/components/LeaveFolderCard';
import { useFolders, useOpenedFolder } from '@sunkwi/steam-kit/features/folders/folders.queries';
import { useVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import Note from '@sunkwi/steam-kit/primitives/note';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';

import { useSnapshot } from '$api/snapshot.queries';
import { CARD } from '$components/common/card.styles';
import CardIcon from '$components/common/CardIcon';
import { UiErrorCode } from '$constants/errors.constants';
import FolderCard from '$features/folders/components/FolderCard';
import { useTrackingEnabled } from '$features/playtime/playtime.queries';
import { t } from '$i18n/i18n';
import { useBusyStore } from '$layout/busy.store';
import { errorMessage } from '$utils/errors.utils';

import { isNameHidden } from '../account-visibility.utils';
import { useAccountsStore } from '../accounts.store';
import AccountCard from './AccountCard';

const AccountGrid = () => {
  const shown = useSnapshot(({
    accounts,
    masked,
    settings,
  }) => ({
    accounts,
    masked,
    scope: settings.search_scope,
  }));
  const problem = useSnapshot(({
    accounts_error: error,
    installations,
  }) => installations.length === 0 ? UiErrorCode.NO_STEAM_INSTALLATION : error) ?? null;
  const search = useAccountsStore((store) => store.search);
  const switchingId = useBusyStore((store) => store.switchingId);
  const tracked = useTrackingEnabled();
  const {
    locked: vaultLocked,
  } = useVault();
  const folders = useFolders();
  const openedFolder = useOpenedFolder();

  if (!shown) {
    return null;
  }

  const {
    accounts,
    masked,
    scope,
  } = shown;
  const searching = search.trim() !== '';
  const leavable = openedFolder !== null && !searching;
  const shownFolders = searching || openedFolder ? [] : folders;
  const shownAccounts = filterAccounts(accounts, {
    folderId: openedFolder?.id ?? null,
    scope,
    search,
  }).sort((left, right) => right.last_login_seconds - left.last_login_seconds);
  const badges = new Map(openedFolder
    ? []
    : folders.map((folder) => [
        folder.id,
        folder,
      ]));
  const empty = shownAccounts.length === 0 && shownFolders.length === 0 && !leavable;
  const nothingSaved = rich(t.accounts_empty, {
    button: '+',
  });

  return (
    <>
      <FormError message={problem && errorMessage(problem)} />
      <div
        className="grid auto-rows-fr grid-cols-[repeat(auto-fill,minmax(--spacing(42),1fr))] items-start gap-2.5 pb-2"
        data-slot="account-grid"
        data-switching={switchingId === null ? undefined : true}
      >
        {shownFolders.map((folder) => <FolderCard folder={folder} key={folder.id} />)}
        {leavable && <LeaveFolderCard className={CARD} frame={CardIcon} />}
        {shownAccounts.map((account) => (
          <AccountCard
            account={account}
            folder={badges.get(account.folder_id ?? '') ?? null}
            hidden={isNameHidden(account, masked)}
            key={account.steam_id}
            switching={account.steam_id === switchingId}
            tracked={tracked}
            vaultLocked={vaultLocked}
          />
        ))}
      </div>
      {leavable && openedFolder.system === true && (
        <Note className="mt-0.5"><MessageText content={t.guard_saved_folder_description()} /></Note>
      )}
      {empty && !problem && (
        <p className="p-7 text-center text-muted-foreground">
          <MessageText content={accounts.length === 0 ? nothingSaved : t.accounts_search_empty()} />
        </p>
      )}
    </>
  );
};

export default AccountGrid;
