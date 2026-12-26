import Avatar from '@sunkwi/steam-kit/components/Avatar';
import CopyButton from '@sunkwi/steam-kit/components/CopyButton';
import FolderGlyph from '@sunkwi/steam-kit/components/FolderGlyph';
import { codeCopyKey, copyGuardCode } from '@sunkwi/steam-kit/features/steam-guard/copy-code.utils';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import ContextMenu, { ContextMenuContent, ContextMenuTrigger } from '@sunkwi/steam-kit/primitives/context-menu';
import type { FolderLookType } from '@sunkwi/steam-kit/types/people.types';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { tintStyle } from '@sunkwi/steam-kit/utils/folder-style.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';
import {
  Eye,
  Hourglass,
  ShieldCheck,
} from 'lucide-react';
import type { KeyboardEvent, MouseEvent } from 'react';

import type { AccountDto } from '$bindings/AccountDto';
import { CARD, CARD_ACTION } from '$components/common/card.styles';
import Spinner from '$components/common/Spinner';
import { t } from '$i18n/i18n';

import { openAccountDetails } from '../accounts.store';
import { switchAccount } from '../switch-account.actions';
import AccountFooter from './AccountFooter';
import AccountMenu from './AccountMenu';

const ACTION_ICON_SIZE = 15;
const AVATAR_SIZE = 56;
const FOLDER_ICON_SIZE = 13;
const GUARD_ICON_SIZE = 14;
const HINT_ICON_SIZE = 12;

type AccountCardPropsType = {
  account: AccountDto;
  folder: FolderLookType | null;
  hidden: boolean;
  switching: boolean;
  tracked: boolean;
  vaultLocked: boolean;
};

const AccountCard = ({
  account,
  folder,
  hidden,
  switching,
  tracked,
  vaultLocked,
}: AccountCardPropsType) => {
  const {
    avatar,
    color,
    display_name: name,
    has_authenticator: authenticated,
    initial,
    is_current: current,
    is_local: local,
    pending,
    steam_id: steamId,
  } = account;

  const openGuard = (): void => {
    if (!local) {
      openGuardDialog(steamId, {
        signIn: false,
      });
    }
  };

  const startSwitch = (): void => {
    if (local) {
      void switchAccount(steamId);
    }
  };

  const openWithKeyboard = (event: KeyboardEvent): void => {
    if (event.target === event.currentTarget && event.key === 'Enter') {
      event.preventDefault();
      openAccountDetails(steamId);
    }
  };

  const openWithButton = (event: MouseEvent): void => {
    event.stopPropagation();
    openAccountDetails(steamId);
  };

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild={true}>
        {/* ! A group, not a button, because it holds buttons of its own. */}
        <div
          aria-label={hidden ? t.common_hidden_value() : name}
          className={cn(
            CARD,
            'cursor-pointer',
            current && 'border-latest shadow-current-account hover:border-latest data-open:border-latest',
            switching && 'in-data-switching:opacity-65',
          )}
          data-slot="account-card"
          onClick={openGuard}
          onDoubleClick={startSwitch}
          onKeyDown={openWithKeyboard}
          ref={tooltip(local ? t.account_card_tooltip() : t.guard_saved_card_tooltip())}
          role="group"
          tabIndex={0}
        >
          {color && (
            <span
              aria-hidden="true"
              className="absolute inset-y-0 left-0 w-1"
              style={{
                background: color,
              }}
            />
          )}
          {folder && (
            <span
              aria-hidden="true"
              className="absolute top-1.5 left-2 inline-flex size-5.5 items-center justify-center rounded-full border border-border-strong bg-panel text-primary [&_svg]:size-3.5"
              data-tooltip={folder.name}
              style={{
                ...tintStyle(folder.color),
                borderColor: folder.color ?? undefined,
              }}
            >
              <FolderGlyph folder={folder} size={folder.system === true ? GUARD_ICON_SIZE : FOLDER_ICON_SIZE} />
            </span>
          )}
          {current && (
            <span
              className={cn(
                'absolute top-2 rounded-2xl bg-latest px-1.75 py-px text-micro font-bold text-bright uppercase',
                folder ? 'left-9.5' : 'left-2.5',
              )}
            >
              {t.account_current()}
            </span>
          )}
          {switching && (
            <span className="absolute inset-0 flex items-center justify-center rounded-[inherit] bg-busy-card">
              <Spinner />
            </span>
          )}
          {authenticated && (
            <CopyButton
              action={() => copyGuardCode(steamId)}
              className={cn(CARD_ACTION, 'top-10 cursor-pointer')}
              copyKey={codeCopyKey(steamId)}
              icon={ShieldCheck}
              label={t.guard_code_copy()}
              tooltip={vaultLocked ? t.guard_code_unlock_copy() : undefined}
            />
          )}
          <button
            aria-label={t.account_details_open()}
            className={cn(CARD_ACTION, 'top-2')}
            data-tooltip={t.account_details_open()}
            onClick={openWithButton}
            onDoubleClick={(event) => event.stopPropagation()}
            type="button"
          >
            <Eye size={ACTION_ICON_SIZE} />
          </button>
          <Avatar
            person={{
              avatar,
              hidden: hidden ? t.common_hidden_value : undefined,
              initial,
            }}
            size={AVATAR_SIZE}
          />
          <span
            aria-hidden={hidden || undefined}
            className={cn('w-full truncate font-semibold text-strong', hidden && 'blur-name')}
            data-tooltip={hidden ? undefined : name}
          >
            {name}
          </span>
          {pending && (
            <span className="inline-flex max-w-full items-center gap-1 text-caption text-caution">
              <Hourglass className="shrink-0" size={HINT_ICON_SIZE} />
              <span className="truncate" data-tooltip={t.account_pending_hint()}>{t.account_pending_hint()}</span>
            </span>
          )}
          <AccountFooter account={account} tracked={tracked} />
        </div>
      </ContextMenuTrigger>
      <ContextMenuContent><AccountMenu steamId={steamId} /></ContextMenuContent>
    </ContextMenu>
  );
};

export default AccountCard;
