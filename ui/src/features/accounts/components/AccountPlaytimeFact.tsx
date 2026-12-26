import Fact from '@sunkwi/steam-kit/components/Fact';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { ChartLine } from 'lucide-react';

import type { AccountDto } from '$bindings/AccountDto';
import { formatPlaytime } from '$features/playtime/playtime.utils';
import { openAccountReport } from '$features/playtime/report.store';
import { t } from '$i18n/i18n';

type AccountPlaytimeFactPropsType = {
  account: Pick<AccountDto, 'playtime_seconds' | 'session_count' | 'steam_id'>;
};

const AccountPlaytimeFact = ({
  account: {
    playtime_seconds: seconds,
    session_count: count,
    steam_id: steamId,
  },
}: AccountPlaytimeFactPropsType) => (
  <Fact className="relative pr-8.5" label={t.playtime_local()}>
    <span className="text-primary">
      <strong>{formatPlaytime(seconds)}</strong>
      {' · '}
      <MessageText
        content={t.report_sessions_count({
          count,
        })}
      />
    </span>
    <button
      aria-label={t.report_open_details()}
      className="absolute inset-y-0 right-1.5 my-auto inline-flex size-6.25 items-center justify-center rounded-lg border border-transparent text-primary hover:border-border-strong"
      data-tooltip={t.report_open_details()}
      onClick={() => void openAccountReport(steamId)}
      type="button"
    >
      <ChartLine size={15} />
    </button>
  </Fact>
);

export default AccountPlaytimeFact;
