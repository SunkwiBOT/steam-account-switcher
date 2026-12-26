import { closeDialog, openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { create } from 'zustand';

import { run } from '$api/commands';
import { DialogId } from '$constants/dialogs.constants';

type SteamClosingStoreType = {
  asking: boolean;
};

export const useSteamClosingStore = create<SteamClosingStoreType>(() => ({
  asking: false,
}));

export const askToForceSteam = (asking: boolean): void => useSteamClosingStore.setState({
  asking,
});

export const showSteamClosing = (closing: boolean): void => {
  askToForceSteam(false);

  if (closing) {
    openDialog(DialogId.STEAM_CLOSING);
  } else {
    closeDialog(DialogId.STEAM_CLOSING);
  }
};

const answer = async (force: boolean): Promise<void> => {
  showSteamClosing(false);
  await run('answer_steam_closing', {
    force,
  });
};

export const forceSteamToClose = (): Promise<void> => answer(true);

export const stopWaitingForSteam = (): Promise<void> => answer(false);
