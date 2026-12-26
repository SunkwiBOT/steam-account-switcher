import { strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { PlaytimeStatus } from '$bindings/PlaytimeStatus';
import { t } from '$i18n/i18n';

import type { ReportColumnType } from './components/ReportTable';
import { ReportColumn, ReportColumnFit } from './playtime.constants';
import { formatPlaytime } from './playtime.utils';
import { statusLabel } from './report-texts.utils';

export const appIdColumn = <Row extends {
  app_id: string;
}>(): ReportColumnType<Row> => ({
  fit: ReportColumnFit.VALUE,
  id: ReportColumn.APP_ID,
  label: t.steam_ids_app(),
  text: (row) => strong(row.app_id),
});

export const playtimeColumn = <Row extends {
  seconds: number;
}>(): ReportColumnType<Row> => ({
  fit: ReportColumnFit.VALUE,
  id: ReportColumn.PLAYTIME,
  label: t.playtime_title(),
  text: (row) => strong(formatPlaytime(row.seconds)),
});

export const sessionsColumn = <Row extends {
  sessions: number;
}>(): ReportColumnType<Row> => ({
  fit: ReportColumnFit.VALUE,
  id: ReportColumn.SESSIONS,
  label: t.report_sessions_label(),
  text: (row) => strong(row.sessions),
});

export const statusColumn = <Row extends {
  status: PlaytimeStatus;
}>(): ReportColumnType<Row> => ({
  fit: ReportColumnFit.VALUE,
  id: ReportColumn.STATUS,
  label: t.report_status_label(),
  text: (row) => statusLabel(row.status),
});
