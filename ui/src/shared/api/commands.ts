import { createCommands } from '@sunkwi/steam-kit/api/commands.utils';
import { createUseCommand } from '@sunkwi/steam-kit/api/use-command.utils';
import { accountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';

import type { SnapshotDto } from '$bindings/SnapshotDto';

import type { AppCommandsType } from './commands.types';
import { applySnapshot, isSnapshot } from './snapshot.queries';
import { invoke } from './transport';

export const {
  request,
  run,
} = createCommands<AppCommandsType, SnapshotDto>({
  accountById,
  applySnapshot,
  invoke,
  isSnapshot,
});

export const useCommand = createUseCommand<AppCommandsType>(run);
