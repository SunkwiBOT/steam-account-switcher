import type { MessagePartType, MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { formatDate } from '@sunkwi/steam-kit/utils/format.utils';
import {
  inline,
  messageText,
  rich,
  strong,
} from '@sunkwi/steam-kit/utils/messages.utils';

import { EndReason } from '$bindings/EndReason';
import { PlaytimeStatus } from '$bindings/PlaytimeStatus';
import type { ReportDto } from '$bindings/ReportDto';
import type { SessionDto } from '$bindings/SessionDto';
import { TrackingMode } from '$bindings/TrackingMode';
import { rankLabel } from '$features/ranks/ranks.utils';
import { t } from '$i18n/i18n';

import { formatPlaytime } from './playtime.utils';

export const reportSummary = ({
  account_count: accounts,
  game_count: games,
  machine,
  session_count: sessions,
  total_seconds: seconds,
}: ReportDto): MessageType => rich(t.report_summary, {
  count: inline(machine
    ? t.accounts_count({
        count: accounts,
      })
    : t.report_sessions_count({
        count: sessions,
      })),
  games: inline(t.report_games_count({
    count: games,
  })),
  time: formatPlaytime(seconds),
});

export const reportStatistics = ({
  statistics,
}: ReportDto): MessageType => rich(t.report_statistics, {
  average: formatPlaytime(statistics.average_session_seconds),
  longest: formatPlaytime(statistics.longest_session_seconds),
  sessions: statistics.session_count,
  since: formatDate(statistics.history_started_at),
});

export const reportNotice = ({
  machine,
  rank,
  statistics,
}: ReportDto): MessageType => {
  const history = rich(t.report_history, {
    since: formatDate(statistics.history_started_at),
  });

  return machine
    ? history
    : [
        ...history,
        ...inline(' · '),
        ...rich(t.report_rank, {
          rank: rankLabel(rank),
        }),
      ];
};

export const statusLabel = (status: PlaytimeStatus): string => status === PlaytimeStatus.RUNNING
  ? t.report_status_running()
  : '';

export const coverageLabel = (coverage: TrackingMode): string => coverage === TrackingMode.FULL
  ? t.report_coverage_full()
  : t.report_coverage_partial();

const END_REASONS: Readonly<Record<EndReason, () => string>> = {
  [EndReason.PROCESS_EXIT]: () => t.session_end_process_exit(),
  [EndReason.PROCESS_MISSING_AFTER_RESTART]: () => t.session_end_missing_after_restart(),
  [EndReason.REPLACED_BY_NEW_LAUNCH]: () => t.session_end_new_launch(),
  [EndReason.ROOT_PROCESS_EXIT_LOG]: () => t.session_end_root_process_exit(),
  [EndReason.STEAM_RUNNING_LIST]: () => t.session_end_steam_stopped(),
  [EndReason.TRACKING_DISABLED]: () => t.session_end_tracking_disabled(),
  [EndReason.UNKNOWN]: () => t.common_unknown(),
};

export const sessionEnd = ({
  end_reason: endReason,
  exit_code: code,
  status,
}: SessionDto): MessageType => {
  if (status === PlaytimeStatus.RUNNING) {
    return t.report_status_running();
  }

  const reason = END_REASONS[endReason ?? EndReason.UNKNOWN]();

  return code === null
    ? reason
    : rich(t.session_end_with_code, {
        code,
        reason: inline(reason),
      });
};

export const sessionTooltip = (session: SessionDto): MessageType => {
  const {
    account_name: name,
    ended_at: endedAt,
    process_create_time: createdAt,
  } = session;
  const lines: MessagePartType[][] = [
    [
      ...strong(session.game_name),
      ...inline(' · '),
      ...strong(session.display_name),
    ],
    rich(t.session_id, {
      value: session.session_id,
    }),
    rich(t.session_account, {
      value: name ?? t.common_hidden_value(),
    }),
    rich(t.session_launch, {
      value: formatDate(session.launch_timestamp),
    }),
    rich(t.session_counted_from, {
      value: formatDate(session.started_at),
    }),
    endedAt === null
      ? []
      : rich(t.session_ended, {
          value: formatDate(endedAt),
        }),
    rich(t.session_pid, {
      value: session.root_pid ?? t.common_unavailable(),
    }),
    rich(t.session_created, {
      value: createdAt === null ? t.common_unavailable() : formatDate(createdAt),
    }),
    rich(t.session_coverage, {
      value: coverageLabel(session.coverage),
    }),
    rich(t.session_end, {
      value: messageText(sessionEnd(session)),
    }),
  ];

  return lines
    .filter((line) => line.length > 0)
    .flatMap((line, index) => index === 0
      ? line
      : [
          ...inline('\n'),
          ...line,
        ]);
};
