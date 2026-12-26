import { checkForUpdateIfDue } from '@sunkwi/steam-kit/features/updates/updates.store';

import { currentSnapshot } from '$api/snapshot.queries';

export const checkForUpdateOnSchedule = async (startup: boolean): Promise<void> => {
  const settings = currentSnapshot()?.settings;

  // ! Unread, they may say never to contact GitHub.
  if (settings) {
    await checkForUpdateIfDue({
      interval: settings.update_interval,
      savedCheckAt: settings.last_update_check_at,
    }, startup);
  }
};
