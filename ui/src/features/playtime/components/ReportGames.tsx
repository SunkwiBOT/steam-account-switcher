import { strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { GameDto } from '$bindings/GameDto';
import type { MachineGameDto } from '$bindings/MachineGameDto';
import type { ReportDto } from '$bindings/ReportDto';
import { t } from '$i18n/i18n';

import { ReportColumn, ReportColumnFit } from '../playtime.constants';
import {
  appIdColumn,
  playtimeColumn,
  sessionsColumn,
  statusColumn,
} from '../report-columns.utils';
import ReportTable, { type ReportColumnType } from './ReportTable';

type ReportGamesPropsType = {
  report: ReportDto;
};

const nameColumn = <Game extends GameDto | MachineGameDto>(): ReportColumnType<Game> => ({
  fit: ReportColumnFit.NAME,
  id: ReportColumn.GAME,
  label: t.report_game_label(),
  text: (game) => game.name,
});

const ReportGames = ({
  report,
}: ReportGamesPropsType) => {
  const shared = {
    className: 'mt-2.5',
    empty: t.report_games_empty(),
  };

  return report.machine
    ? (
        <ReportTable
          {...shared}
          columns={[
            nameColumn<MachineGameDto>(),
            appIdColumn(),
            {
              fit: ReportColumnFit.VALUE,
              id: ReportColumn.ACCOUNTS,
              label: t.accounts_label(),
              text: (game) => strong(game.accounts),
            },
            sessionsColumn(),
            playtimeColumn(),
            statusColumn(),
          ]}
          idOf={(game) => game.app_id}
          rows={report.machine_games}
        />
      )
    : (
        <ReportTable
          {...shared}
          columns={[
            nameColumn<GameDto>(),
            appIdColumn(),
            sessionsColumn(),
            playtimeColumn(),
            statusColumn(),
          ]}
          idOf={(game) => game.app_id}
          rows={report.games}
        />
      );
};

export default ReportGames;
