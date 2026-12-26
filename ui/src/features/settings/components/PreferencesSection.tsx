import LanguageCard from '@sunkwi/steam-kit/features/settings/components/LanguageCard';
import SearchCard from '@sunkwi/steam-kit/features/settings/components/SearchCard';
import SettingsCards from '@sunkwi/steam-kit/features/settings/components/SettingsCards';

import {
  editSetting,
  useSetting,
  useSettingsState,
} from '../settings-draft.store';
import PrivacyCard from './PrivacyCard';
import StartupCard from './StartupCard';

const PreferencesSection = () => {
  const language = useSetting('language');
  const searchScope = useSetting('searchScope');
  const {
    saving,
  } = useSettingsState();

  return language && (
    <SettingsCards>
      <LanguageCard disabled={saving} onChange={(chosen) => editSetting('language', chosen)} value={language} />
      {searchScope && (
        <SearchCard disabled={saving} onChange={(scope) => editSetting('searchScope', scope)} value={searchScope} />
      )}
      <StartupCard />
      <PrivacyCard />
    </SettingsCards>
  );
};

export default PreferencesSection;
