import AccountColourItems from '@sunkwi/steam-kit/features/folders/components/AccountColourItems';
import AccountFolderItems from '@sunkwi/steam-kit/features/folders/components/AccountFolderItems';
import { identifierCopyKey } from '@sunkwi/steam-kit/features/steam-guard/copy-code.utils';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { useVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import { ContextMenuItem, ContextMenuSeparator } from '@sunkwi/steam-kit/primitives/context-menu';
import { copyValue } from '@sunkwi/steam-kit/stores/copy.store';
import { accountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';
import { MenuItemVariant } from '@sunkwi/steam-kit/utils/menu.styles';
import {
  ArrowRightLeft,
  Copy,
  ShieldCheck,
  SquarePen,
  Trash2,
} from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import { t } from '$i18n/i18n';

import { guardActionLabel } from '../account-guard.utils';
import { removeAccount } from '../accounts.actions';
import { openAccountDetails } from '../accounts.store';
import { switchAccount } from '../switch-account.actions';

type AccountMenuPropsType = {
  steamId: string;
};

const copySteamId = (steamId: string): void => {
  void copyValue({
    account: accountById(steamId),
    copyKey: identifierCopyKey(steamId, steamId),
    label: t.steam_ids_64(),
    value: steamId,
  });
};

// ! Reads its account itself: a card whose name changes does not draw a closed menu again.
const AccountMenu = ({
  steamId,
}: AccountMenuPropsType) => {
  const account = useSnapshot(({
    accounts,
  }) => accounts.find((entry) => entry.steam_id === steamId));
  const vault = useVault();

  if (!account) {
    return null;
  }

  const {
    is_local: local,
  } = account;

  return (
    <>
      {local && (
        <ContextMenuItem onSelect={() => void switchAccount(steamId)} variant={MenuItemVariant.ACCENT}>
          <ArrowRightLeft size={16} />
          {t.account_switch_action()}
        </ContextMenuItem>
      )}
      <ContextMenuItem onSelect={() => copySteamId(steamId)} variant={MenuItemVariant.DEFAULT}>
        <Copy size={16} />
        {t.steam_ids_copy_64()}
      </ContextMenuItem>
      <ContextMenuItem
        onSelect={() => openGuardDialog(steamId, {
          signIn: false,
        })}
        variant={MenuItemVariant.DEFAULT}
      >
        <ShieldCheck size={17} />
        {guardActionLabel(account, vault)}
      </ContextMenuItem>
      {local && (
        <>
          <ContextMenuSeparator />
          <AccountFolderItems account={account} announced={false} />
        </>
      )}
      <ContextMenuSeparator />
      <AccountColourItems account={account} />
      <ContextMenuSeparator />
      <ContextMenuItem onSelect={() => openAccountDetails(steamId)} variant={MenuItemVariant.DEFAULT}>
        <SquarePen size={16} />
        {t.account_details_menu()}
      </ContextMenuItem>
      <ContextMenuItem onSelect={() => removeAccount(steamId)} variant={MenuItemVariant.DESTRUCTIVE}>
        <Trash2 size={16} />
        {local ? t.account_remove_action() : t.guard_saved_delete()}
      </ContextMenuItem>
    </>
  );
};

export default AccountMenu;
