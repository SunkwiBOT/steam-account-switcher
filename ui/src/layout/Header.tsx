import { SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import UpdateButton from '@sunkwi/steam-kit/features/updates/components/UpdateButton';
import { ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import IconButton from '@sunkwi/steam-kit/primitives/icon-button';
import { openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';
import { useMutation } from '@tanstack/react-query';
import {
  Plus,
  RefreshCw,
  Settings,
} from 'lucide-react';

import { openRepository } from '$api/repository';
import { useSnapshot } from '$api/snapshot.queries';
import { APP_ICON } from '$constants/app.constants';
import { addAccount, syncSnapshot } from '$features/accounts/accounts.actions';
import AccountSearch from '$features/accounts/components/AccountSearch';
import InstallationSelect from '$features/installations/components/InstallationSelect';
import { t } from '$i18n/i18n';

import ActiveGames from './ActiveGames';
import { useBusyStore } from './busy.store';

const Header = () => {
  const switching = useBusyStore((store) => store.switchingId !== null);
  const choosesInstallation = useSnapshot(({
    settings,
  }) => settings.show_installation_selector) !== false;
  const {
    isPending: refreshing,
    mutate: refresh,
  } = useMutation({
    mutationFn: () => syncSnapshot('refresh'),
    onError: (e: unknown) => sayError(e),
  });

  return (
    <header className="flex items-center gap-3.5 border-b bg-panel px-3.5 pt-3 pb-2.5">
      <button
        aria-label={t.project_open_tooltip()}
        className="flex shrink-0 items-center rounded-xl border border-transparent hover:border-border-strong"
        data-tooltip={t.project_open_tooltip()}
        onClick={() => void openRepository()}
        type="button"
      >
        <img alt="" className="size-8.5" draggable={false} src={APP_ICON} />
      </button>
      <div className="flex min-w-0 items-center gap-1.5">
        <IconButton
          busy={refreshing}
          icon={RefreshCw}
          label={refreshing ? t.accounts_refresh_pending() : t.accounts_refresh()}
          onClick={() => refresh()}
          variant={ButtonVariant.TOOLBAR}
        />
        <IconButton
          disabled={switching}
          icon={Plus}
          iconSize={18}
          label={t.account_add_title()}
          onClick={addAccount}
          variant={ButtonVariant.TOOLBAR}
        />
        <IconButton
          icon={Settings}
          label={t.settings_title()}
          onClick={() => openDialog(SETTINGS_DIALOG)}
          variant={ButtonVariant.TOOLBAR}
        />
        <UpdateButton />
        <ActiveGames />
      </div>
      <div className="flex min-w-106 flex-1 items-center justify-end gap-2">
        {choosesInstallation && <InstallationSelect />}
        <AccountSearch />
      </div>
    </header>
  );
};

export default Header;
