import AccountCaption from '@sunkwi/steam-kit/components/AccountCaption';
import AppDialog from '@sunkwi/steam-kit/components/AppDialog';
import ColourSwatches from '@sunkwi/steam-kit/components/ColourSwatches';
import { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import { setAccountColour } from '@sunkwi/steam-kit/features/folders/folders.actions';
import { SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import { GUARD_DIALOG } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { VAULT_DIALOG } from '@sunkwi/steam-kit/features/vault/vault.store';
import useKitAccount from '@sunkwi/steam-kit/hooks/useKitAccount';
import {
  DialogHeader,
  DialogSize,
  DialogText,
} from '@sunkwi/steam-kit/primitives/dialog';
import Note from '@sunkwi/steam-kit/primitives/note';
import { useDialogsStore } from '@sunkwi/steam-kit/stores/dialogs.store';
import {
  NotebookPen,
  Palette,
  Trophy,
  UserRound,
} from 'lucide-react';
import { useEffect } from 'react';

import { useSnapshot } from '$api/snapshot.queries';
import { TALL_DIALOG } from '$components/common/dialog.styles';
import { DialogId } from '$constants/dialogs.constants';
import AccountNotes from '$features/notes/components/AccountNotes';
import { useTrackingEnabled } from '$features/playtime/playtime.queries';
import RankPicker from '$features/ranks/components/RankPicker';
import { t } from '$i18n/i18n';
import { quietly } from '$utils/quietly.utils';

import { syncSnapshot } from '../accounts.actions';
import { closeAccountDetails, useAccountsStore } from '../accounts.store';
import AccountBlock from './AccountBlock';
import AccountDetailsFooter from './AccountDetailsFooter';
import AccountFacts from './AccountFacts';
import AccountFolderBlock from './AccountFolderBlock';
import AccountGuardBlock from './AccountGuardBlock';

const CAPTION_SIZE = 28;
const ROW = 'grid grid-cols-[repeat(auto-fit,minmax(--spacing(65),1fr))] gap-3.5';

const COVERS: readonly string[] = [
  DialogId.REPORT,
  GUARD_DIALOG,
  SETTINGS_DIALOG,
  VAULT_DIALOG,
];

const AccountDetailsDialog = () => {
  const steamId = useAccountsStore((store) => store.openAccountId);
  const account = useSnapshot(({
    accounts,
  }) => accounts.find((entry) => entry.steam_id === steamId));
  const person = useKitAccount(steamId);
  const tracked = useTrackingEnabled();
  const covered = useDialogsStore(({
    dialogs,
  }) => dialogs.some(({
    id,
  }) => COVERS.includes(id)));

  // ! « Already active » cannot be pressed: Steam may have stopped since the last snapshot.
  useEffect(() => void quietly(() => syncSnapshot('snapshot')), []);

  if (!account || !person || covered) {
    return null;
  }

  const {
    color,
    is_local: local,
    note,
    steam_id: id,
  } = account;

  return (
    <AppDialog
      className={TALL_DIALOG}
      id={DialogId.ACCOUNT_DETAILS}
      onClose={closeAccountDetails}
      size={DialogSize.WIDE}
    >
      <DialogHeader
        close={{
          disabled: false,
          label: t.common_close(),
          onClick: closeAccountDetails,
        }}
        icon={UserRound}
        title={t.account_details_title()}
      />
      <DialogText><AccountCaption account={person} bold={true} inline={false} size={CAPTION_SIZE} /></DialogText>
      {!local && <Note className="mt-0.5">{t.guard_saved_account_status()}</Note>}
      <div className="flex min-h-0 flex-auto flex-col gap-3.5 overflow-auto px-0.5 py-1">
        <AccountFacts account={account} person={person} tracked={tracked} />
        <div className={ROW}>
          {local && (
            <AccountBlock framed={true} icon={Trophy} iconSize={PanelIcon.NORMAL} title={t.rank_label()}>
              <RankPicker account={account} />
            </AccountBlock>
          )}
          <AccountGuardBlock account={account} />
        </div>
        <div className={ROW}>
          {local && <AccountFolderBlock account={account} />}
          <AccountBlock framed={false} icon={Palette} iconSize={PanelIcon.NORMAL} title={t.account_colour()}>
            <ColourSwatches disabled={false} onChange={(colour) => setAccountColour(id, colour)} value={color} />
          </AccountBlock>
        </div>
        <AccountBlock framed={false} icon={NotebookPen} iconSize={PanelIcon.NORMAL} title={t.account_notes()}>
          <AccountNotes note={note} steamId={id} />
        </AccountBlock>
      </div>
      <AccountDetailsFooter account={account} tracked={tracked} />
    </AppDialog>
  );
};

export default AccountDetailsDialog;
