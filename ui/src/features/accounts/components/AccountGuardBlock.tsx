import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { useVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import Note from '@sunkwi/steam-kit/primitives/note';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { ShieldCheck } from 'lucide-react';

import type { AccountDto } from '$bindings/AccountDto';
import type { VaultStatusDto } from '$bindings/VaultStatusDto';
import { t } from '$i18n/i18n';
import { errorMessage } from '$utils/errors.utils';

import { guardActionLabel } from '../account-guard.utils';
import AccountBlock from './AccountBlock';

type AccountGuardBlockPropsType = {
  account: AccountDto;
};

const describe = ({
  has_authenticator: authenticated,
  pending,
}: AccountDto, {
  error,
  indexed,
  locked,
}: VaultStatusDto): MessageType => {
  if (error !== null) {
    return errorMessage(error);
  }

  if (pending) {
    return t.account_pending_hint();
  }

  if (authenticated) {
    return locked ? t.guard_status_locked() : t.guard_status_unlocked();
  }

  if (!locked) {
    return t.guard_status_missing();
  }

  return indexed ? t.guard_status_unconfigured() : t.guard_status_unlock_hint();
};

const AccountGuardBlock = ({
  account,
}: AccountGuardBlockPropsType) => {
  const vault = useVault();

  return (
    <AccountBlock framed={true} icon={ShieldCheck} iconSize={PanelIcon.LARGE} title={t.guard_title()}>
      <Note><MessageText content={describe(account, vault)} /></Note>
      <Button
        className="mt-auto self-start"
        icon={ShieldCheck}
        iconSize={PanelIcon.LARGE}
        onClick={() => openGuardDialog(account.steam_id, {
          signIn: false,
        })}
        size={ButtonSize.DEFAULT}
        variant={ButtonVariant.DEFAULT}
      >
        {guardActionLabel(account, vault)}
      </Button>
    </AccountBlock>
  );
};

export default AccountGuardBlock;
