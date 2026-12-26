import {
  changeSnapshot,
  currentSnapshot,
  useSnapshot,
} from '$api/snapshot.queries';
import { invoke } from '$api/transport';
import type { PlaytimeSnapshotDto } from '$bindings/PlaytimeSnapshotDto';

export const isTrackingEnabled = (): boolean => currentSnapshot()?.settings.tracking_enabled !== false;

export const useTrackingEnabled = (): boolean => useSnapshot(({
  settings,
}) => settings.tracking_enabled) !== false;

const applyPlaytime = ({
  accounts: cells,
  active_games: activeGames,
  machine_seconds: machineSeconds,
  playtime_error: error,
}: PlaytimeSnapshotDto): void => {
  const played = new Map(cells.map((cell) => [
    cell.steam_id,
    cell,
  ]));

  changeSnapshot((snapshot) => ({
    ...snapshot,
    accounts: snapshot.accounts.map((account) => {
      const cell = played.get(account.steam_id);

      return cell
        ? {
            ...account,
            playtime_seconds: cell.seconds,
            session_count: cell.session_count,
          }
        : account;
    }),
    active_games: activeGames,
    machine_seconds: machineSeconds,
    playtime_error: error,
  }));
};

export const refreshPlaytime = async (): Promise<void> => applyPlaytime(await invoke('playtime_snapshot'));
