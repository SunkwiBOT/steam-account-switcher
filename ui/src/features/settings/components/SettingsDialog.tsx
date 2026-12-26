import SharedSettingsDialog from '@sunkwi/steam-kit/features/settings/components/SettingsDialog';
import type { SettingsSectionType } from '@sunkwi/steam-kit/features/settings/components/SettingsTabs';
import {
  Download,
  FileText,
  Folder,
  HardDrive,
  Lock,
  SlidersHorizontal,
  Timer,
} from 'lucide-react';

import { t } from '$i18n/i18n';

import { SettingsSection } from '../settings.constants';
import {
  cancelSettings,
  saveSettings,
  useSettingsState,
} from '../settings-draft.store';
import FoldersSection from './FoldersSection';
import InstallationsSection from './InstallationsSection';
import LogsSection from './LogsSection';
import PlaytimeSection from './PlaytimeSection';
import PreferencesSection from './PreferencesSection';
import UpdatesSection from './UpdatesSection';
import VaultSection from './VaultSection';

const SECTIONS: readonly SettingsSectionType[] = [
  {
    content: UpdatesSection,
    icon: Download,
    id: SettingsSection.UPDATES,
    label: () => t.settings_updates_title(),
  },
  {
    content: PreferencesSection,
    icon: SlidersHorizontal,
    id: SettingsSection.PREFERENCES,
    label: () => t.settings_preferences_title(),
  },
  {
    content: FoldersSection,
    icon: Folder,
    id: SettingsSection.FOLDERS,
    label: () => t.settings_folders_title(),
  },
  {
    content: InstallationsSection,
    icon: HardDrive,
    id: SettingsSection.INSTALLATIONS,
    label: () => t.settings_installations_title(),
  },
  {
    content: PlaytimeSection,
    icon: Timer,
    id: SettingsSection.PLAYTIME,
    label: () => t.playtime_title(),
  },
  {
    content: VaultSection,
    icon: Lock,
    id: SettingsSection.VAULT,
    label: () => t.vault_section_title(),
  },
  {
    content: LogsSection,
    icon: FileText,
    id: SettingsSection.LOGS,
    label: () => t.settings_logs_title(),
  },
];

const SettingsDialog = () => {
  const {
    dirty,
    saving,
  } = useSettingsState();

  return (
    <SharedSettingsDialog
      dirty={dirty}
      onCancel={cancelSettings}
      onSave={() => void saveSettings()}
      saving={saving}
      sections={SECTIONS}
    />
  );
};

export default SettingsDialog;
