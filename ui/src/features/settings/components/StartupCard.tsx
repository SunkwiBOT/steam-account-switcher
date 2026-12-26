import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import { loadTray, useStartupStore } from '@sunkwi/steam-kit/features/settings/startup.store';
import { Power } from 'lucide-react';
import { useEffect } from 'react';

import { t } from '$i18n/i18n';

import { useSetting } from '../settings-draft.store';
import SettingSwitch from './SettingSwitch';

const describe = (closeToTray: boolean, tracked: boolean): string => {
  if (closeToTray) {
    return tracked ? t.settings_close_tray_tracking_description() : t.settings_close_tray_description();
  }

  return tracked ? t.settings_close_quit_tracking_description() : t.settings_close_quit_description();
};

const StartupCard = () => {
  const available = useStartupStore((store) => store.autostart?.available);
  const trayShown = useStartupStore((store) => store.trayShown);
  const closeToTray = useSetting('closeToTray') !== false && trayShown;
  const tracked = useSetting('trackingEnabled') !== false;

  useEffect(() => void loadTray(), []);

  return (
    <SectionCard icon={Power} title={t.settings_startup_title()}>
      <SettingSwitch disabled={!available} inverted={false} label={t.settings_autostart_label()} name="autostart" />
      {available === false && <SettingNote>{t.settings_autostart_unavailable()}</SettingNote>}
      <SettingSwitch
        forced={trayShown ? undefined : false}
        inverted={true}
        label={t.settings_close_quit_label()}
        name="closeToTray"
      />
      {!trayShown && <SettingNote>{t.settings_close_no_tray()}</SettingNote>}
      <SettingNote>{describe(closeToTray, tracked)}</SettingNote>
    </SectionCard>
  );
};

export default StartupCard;
