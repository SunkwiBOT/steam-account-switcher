import { createDesktopTransport } from '@sunkwi/steam-kit/api/desktop-transport.utils';

import type { AppCommandsType, AppEventsType } from './commands.types';

export const {
  invoke,
  listen,
} = createDesktopTransport<AppCommandsType, AppEventsType>();
