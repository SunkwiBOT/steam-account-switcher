import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { invoke } from './transport';

export const openRepository = async (): Promise<void> => {
  try {
    await invoke('open_repository');
  } catch (e: unknown) {
    sayError(e);
  }
};
