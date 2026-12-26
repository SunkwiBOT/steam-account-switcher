import { strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { ReportDto } from '$bindings/ReportDto';
import { t } from '$i18n/i18n';

import useReportPerson from '../hooks/useReportPerson';
import { ReportColumn, ReportColumnFit } from '../playtime.constants';
import { playtimeColumn, statusColumn } from '../report-columns.utils';
import ReportTable from './ReportTable';

type ReportAccountsPropsType = {
  report: ReportDto;
};

const ReportAccounts = ({
  report,
}: ReportAccountsPropsType) => (
  <ReportTable
    className="mt-2.5"
    columns={[
      {
        fit: ReportColumnFit.NAME,
        id: ReportColumn.ACCOUNT,
        label: t.account_display_name(),
        person: useReportPerson(),
        text: (account) => account.display_name,
      },
      {
        fit: ReportColumnFit.NAME,
        id: ReportColumn.LOGIN_NAME,
        label: t.account_login_name(),
        text: (account) => account.account_name,
      },
      {
        fit: ReportColumnFit.VALUE,
        id: ReportColumn.GAMES,
        label: t.report_games_label(),
        text: (account) => strong(account.games),
      },
      playtimeColumn(),
      statusColumn(),
    ]}
    empty={t.report_accounts_empty()}
    idOf={(account) => account.account_id}
    rows={report.accounts}
  />
);

export default ReportAccounts;
