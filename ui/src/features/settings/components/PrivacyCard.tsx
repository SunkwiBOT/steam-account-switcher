import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import { Eye } from 'lucide-react';

import { t } from '$i18n/i18n';

import SettingSwitch from './SettingSwitch';

const PrivacyCard = () => (
  <SectionCard icon={Eye} title={t.settings_privacy_title()}>
    <SettingSwitch inverted={false} label={t.settings_privacy_hide_login_names()} name="masked" />
    <SettingSwitch inverted={true} label={t.settings_privacy_hide_ids()} name="steamIdsVisible" />
  </SectionCard>
);

export default PrivacyCard;
