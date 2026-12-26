import { createSnapshotStore, type ReceivedSnapshotType } from '@sunkwi/steam-kit/api/snapshot-store.utils';

import type { AccountDto } from '$bindings/AccountDto';
import type { SnapshotDto } from '$bindings/SnapshotDto';

import { queryClient } from './query-client';
import { invoke } from './transport';

export type SnapshotType = ReceivedSnapshotType<SnapshotDto>;

export const {
  applySnapshot,
  changeSnapshot,
  currentSnapshot,
  refetchSnapshot,
  subscribeToSnapshot,
  useSnapshot,
} = createSnapshotStore<SnapshotDto>({
  fetch: () => invoke('snapshot'),
  queryClient,
});

export const isSnapshot = (value: unknown): value is SnapshotDto => {
  const named = typeof value === 'object' && value !== null && 'revision' in value;

  return named && 'accounts' in value && 'installations' in value && 'settings' in value;
};

export const accountById = (steamId: string): AccountDto | null => {
  const accounts = currentSnapshot()?.accounts ?? [];

  return accounts.find((account) => account.steam_id === steamId) ?? null;
};
