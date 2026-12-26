import Dialogs from '@sunkwi/steam-kit/components/Dialogs';
import { BACKUP_DIALOG } from '@sunkwi/steam-kit/features/backup/backup.store';
import BackupDialog from '@sunkwi/steam-kit/features/backup/components/BackupDialog';
import Breadcrumb from '@sunkwi/steam-kit/features/folders/components/Breadcrumb';
import FolderEditorDialog from '@sunkwi/steam-kit/features/folders/components/FolderEditorDialog';
import FolderNameDialog from '@sunkwi/steam-kit/features/folders/components/FolderNameDialog';
import { FOLDER_EDITOR_DIALOG, FOLDER_NAME_DIALOG } from '@sunkwi/steam-kit/features/folders/folders.store';
import { SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import { GUARD_DIALOG } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import UpdateDialog from '@sunkwi/steam-kit/features/updates/components/UpdateDialog';
import { UPDATE_DIALOG } from '@sunkwi/steam-kit/features/updates/updates.store';
import VaultDialog from '@sunkwi/steam-kit/features/vault/components/VaultDialog';
import VaultOfferDialog from '@sunkwi/steam-kit/features/vault/components/VaultOfferDialog';
import VaultPasswordDialog from '@sunkwi/steam-kit/features/vault/components/VaultPasswordDialog';
import {
  VAULT_DIALOG,
  VAULT_OFFER_DIALOG,
  VAULT_PASSWORD_DIALOG,
} from '@sunkwi/steam-kit/features/vault/vault.store';

import { DialogId } from '$constants/dialogs.constants';
import AccountDetailsDialog from '$features/accounts/components/AccountDetailsDialog';
import AccountGrid from '$features/accounts/components/AccountGrid';
import SteamClosingDialog from '$features/accounts/components/SteamClosingDialog';
import ReportDialog from '$features/playtime/components/ReportDialog';
import SettingsDialog from '$features/settings/components/SettingsDialog';
import SteamGuardDialog from '$features/steam-guard/components/SteamGuardDialog';

import { useBusy } from './busy.store';
import BusyOverlay from './BusyOverlay';
import Footer from './Footer';
import Header from './Header';

const DIALOGS = {
  [BACKUP_DIALOG]: BackupDialog,
  [DialogId.ACCOUNT_DETAILS]: AccountDetailsDialog,
  [DialogId.REPORT]: ReportDialog,
  [DialogId.STEAM_CLOSING]: SteamClosingDialog,
  [FOLDER_EDITOR_DIALOG]: FolderEditorDialog,
  [FOLDER_NAME_DIALOG]: FolderNameDialog,
  [GUARD_DIALOG]: SteamGuardDialog,
  [SETTINGS_DIALOG]: SettingsDialog,
  [UPDATE_DIALOG]: UpdateDialog,
  [VAULT_DIALOG]: VaultDialog,
  [VAULT_OFFER_DIALOG]: VaultOfferDialog,
  [VAULT_PASSWORD_DIALOG]: VaultPasswordDialog,
};

const Interface = () => (
  <>
    <div className="flex min-h-0 flex-auto flex-col" inert={useBusy()}>
      <Header />
      <Breadcrumb className="relative z-3 min-h-10.5 py-2" decorated={false} />
      <main className="flex min-h-0 flex-auto flex-col gap-2.5 overflow-x-hidden overflow-y-auto px-3.5 pb-2.5">
        <AccountGrid />
      </main>
      <Footer />
      <Dialogs dialogs={DIALOGS} />
    </div>
    <BusyOverlay />
  </>
);

export default Interface;
