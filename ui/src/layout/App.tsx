import AppRoot from '@sunkwi/steam-kit/components/AppRoot';

import { queryClient } from '$api/query-client';
import { t } from '$i18n/i18n';
import { useLocale } from '$i18n/locale.store';

import Interface from './Interface';

const App = () => {
  const locale = useLocale();

  return (
    <AppRoot
      locale={locale}
      queryClient={queryClient}
      toastsLabel={t.toast_region_label({}, {
        locale,
      })}
    >
      <Interface />
    </AppRoot>
  );
};

export default App;
