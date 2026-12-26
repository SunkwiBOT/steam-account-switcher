import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { DialogFooter } from '@sunkwi/steam-kit/primitives/dialog';
import {
  ArrowRightLeft,
  Timer,
  Trash2,
} from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import type { AccountDto } from '$bindings/AccountDto';
import { openAccountReport, useReportStore } from '$features/playtime/report.store';
import { t } from '$i18n/i18n';

import { removeAccount } from '../accounts.actions';
import { switchAccount } from '../switch-account.actions';

type AccountDetailsFooterPropsType = {
  account: Pick<AccountDto, 'is_current' | 'is_local' | 'steam_id'>;
  tracked: boolean;
};

const AccountDetailsFooter = ({
  account: {
    is_current: current,
    is_local: local,
    steam_id: steamId,
  },
  tracked,
}: AccountDetailsFooterPropsType) => {
  const loadingId = useReportStore((store) => store.loadingId);
  const installed = useSnapshot(({
    installations,
  }) => installations.length > 0) === true;
  const running = useSnapshot((snapshot) => snapshot.steam_running) === true;
  const active = current && running;
  const start = current ? t.account_start_action() : t.account_switch_action();

  return (
    <DialogFooter>
      <Button
        icon={Trash2}
        onClick={() => removeAccount(steamId)}
        size={ButtonSize.DEFAULT}
        variant={ButtonVariant.DESTRUCTIVE}
      >
        {local ? t.common_remove() : t.guard_saved_delete()}
      </Button>
      {tracked && (
        <Button
          busy={loadingId === steamId}
          busyLabel={t.playtime_loading()}
          disabled={loadingId !== null || !installed}
          icon={Timer}
          onClick={() => void openAccountReport(steamId)}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DEFAULT}
        >
          {t.playtime_title()}
        </Button>
      )}
      {local && (
        <Button
          disabled={active}
          icon={ArrowRightLeft}
          onClick={() => void switchAccount(steamId)}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.PRIMARY}
        >
          {active ? t.account_active_status() : start}
        </Button>
      )}
    </DialogFooter>
  );
};

export default AccountDetailsFooter;
