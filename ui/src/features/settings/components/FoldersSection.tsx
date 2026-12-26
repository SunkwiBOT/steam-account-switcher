import SharedFoldersSection from '@sunkwi/steam-kit/features/settings/components/FoldersSection';

import { t } from '$i18n/i18n';

const FoldersSection = () => (
  <SharedFoldersSection description={t.folder_settings_description()} managedLabel={t.folder_managed()} />
);

export default FoldersSection;
