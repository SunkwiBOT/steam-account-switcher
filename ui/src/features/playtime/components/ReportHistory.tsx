import { formatDate } from '@sunkwi/steam-kit/utils/format.utils';
import { strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { ReportDto } from '$bindings/ReportDto';
import type { SessionDto } from '$bindings/SessionDto';
import { t } from '$i18n/i18n';

import useReportPerson from '../hooks/useReportPerson';
import { ReportColumn, ReportColumnFit } from '../playtime.constants';
import { formatPlaytime } from '../playtime.utils';
import { appIdColumn } from '../report-columns.utils';
import {
  coverageLabel,
  sessionEnd,
  sessionTooltip,
} from '../report-texts.utils';
import ReportTable, { type ReportColumnType } from './ReportTable';

type ReportHistoryPropsType = {
  report: ReportDto;
};

const ReportHistory = ({
  report,
}: ReportHistoryPropsType) => {
  const personOf = useReportPerson();
  const avatars = new Map(report.accounts.map((account) => [
    account.account_id,
    account.avatar,
  ]));
  const accountColumn: ReportColumnType<SessionDto> = {
    fit: ReportColumnFit.NAME,
    id: ReportColumn.ACCOUNT,
    label: t.account_label(),
    person: (session) => personOf({
      ...session,
      avatar: avatars.get(session.account_id) ?? null,
    }),
    text: (session) => session.display_name,
  };
  const columns: ReportColumnType<SessionDto>[] = [
    {
      fit: ReportColumnFit.NAME,
      id: ReportColumn.GAME,
      label: t.report_game_label(),
      text: (session) => session.game_name,
    },
    appIdColumn(),
    {
      fit: ReportColumnFit.VALUE,
      id: ReportColumn.STARTED,
      label: t.report_started_label(),
      text: (session) => strong(formatDate(session.started_at)),
    },
    {
      fit: ReportColumnFit.VALUE,
      id: ReportColumn.ENDED,
      label: t.report_ended_label(),
      text: ({
        ended_at: endedAt,
      }) => endedAt === null ? t.report_status_running() : strong(formatDate(endedAt)),
    },
    {
      fit: ReportColumnFit.VALUE,
      id: ReportColumn.DURATION,
      label: t.report_duration_label(),
      text: (session) => strong(formatPlaytime(session.seconds)),
    },
    {
      fit: ReportColumnFit.VALUE,
      id: ReportColumn.COVERAGE,
      label: t.report_coverage_label(),
      text: (session) => coverageLabel(session.coverage),
    },
    {
      fit: ReportColumnFit.TEXT,
      id: ReportColumn.END,
      label: t.report_end_label(),
      text: sessionEnd,
    },
  ];

  return (
    <ReportTable
      className="mt-2.5"
      columns={report.machine
        ? [
            accountColumn,
            ...columns,
          ]
        : columns}
      empty={t.report_history_empty()}
      hint={sessionTooltip}
      idOf={(session) => session.session_id}
      rows={report.sessions}
    />
  );
};

export default ReportHistory;
