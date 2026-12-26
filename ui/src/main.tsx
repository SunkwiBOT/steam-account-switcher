import '@fontsource-variable/inter';
import './styles/globals.css';

import { Language } from '@sunkwi/steam-kit/constants/language.constants';
import { suppressNativeContextMenu } from '@sunkwi/steam-kit/utils/context-menu.utils';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { startBridge } from '$app/bridge';
import { connectKit } from '$app/kit-host';
import { applyLanguage } from '$i18n/locale.store';
import App from '$layout/App';

const start = async (): Promise<void> => {
  const root = document.getElementById('app');

  if (!root) {
    throw new Error('Missing #app element');
  }

  connectKit();
  applyLanguage(Language.AUTO);
  suppressNativeContextMenu();

  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );

  await startBridge();
};

start().catch(sayError);
