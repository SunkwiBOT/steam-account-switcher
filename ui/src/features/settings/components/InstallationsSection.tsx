import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import NewEntryField from '@sunkwi/steam-kit/features/settings/components/NewEntryField';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import SettingsCards from '@sunkwi/steam-kit/features/settings/components/SettingsCards';
import SettingsList from '@sunkwi/steam-kit/features/settings/components/SettingsList';
import { HardDrive } from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import InstallationRow from '$features/installations/components/InstallationRow';
import { addInstallation } from '$features/installations/installations.actions';
import { t } from '$i18n/i18n';

import SettingSwitch from './SettingSwitch';

const InstallationsSection = () => {
  const settings = useSnapshot((snapshot) => snapshot.settings);
  const entries = settings?.entries ?? [];

  return (
    <SettingsCards>
      <SectionCard className="col-span-full" icon={HardDrive} title={t.settings_installations_page_title()}>
        <SettingSwitch inverted={false} label={t.installation_selector_label()} name="showInstallationSelector" />
        <SettingsList empty={entries.length === 0 ? t.installation_empty() : null}>
          {entries.map((entry) => <InstallationRow entry={entry} key={entry.root} />)}
        </SettingsList>
        <NewEntryField label={t.installation_path_placeholder()} onAdd={addInstallation} />
        <SettingNote>{t.installation_settings_description()}</SettingNote>
        <p className="mt-2.5 text-caption break-all text-muted-foreground"><strong>{settings?.database_path}</strong></p>
      </SectionCard>
    </SettingsCards>
  );
};

export default InstallationsSection;
