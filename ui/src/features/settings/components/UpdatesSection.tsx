import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import SettingsCards from '@sunkwi/steam-kit/features/settings/components/SettingsCards';
import UpdateScheduleSelect from '@sunkwi/steam-kit/features/settings/components/UpdateScheduleSelect';
import LastUpdateCheck from '@sunkwi/steam-kit/features/updates/components/LastUpdateCheck';
import UpdateActions from '@sunkwi/steam-kit/features/updates/components/UpdateActions';
import UpdateSource from '@sunkwi/steam-kit/features/updates/components/UpdateSource';
import UpdateStatus from '@sunkwi/steam-kit/features/updates/components/UpdateStatus';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import FieldLabel from '@sunkwi/steam-kit/primitives/field-label';
import { Download, ExternalLink } from 'lucide-react';

import { useAppInfo } from '$api/app-info.queries';
import { openRepository } from '$api/repository';
import { useSnapshot } from '$api/snapshot.queries';
import { t } from '$i18n/i18n';

import {
  editSetting,
  useSetting,
  useSettingsState,
} from '../settings-draft.store';

const UpdatesSection = () => {
  const {
    repository,
    version,
  } = useAppInfo();
  const savedCheckAt = useSnapshot(({
    settings,
  }) => settings.last_update_check_at) ?? null;
  const interval = useSetting('updateInterval');
  const {
    saving,
  } = useSettingsState();

  return (
    <SettingsCards>
      <SectionCard className="col-span-full" icon={Download} title={t.settings_updates_title()}>
        <SettingNote>
          {t.updates_installed_version()}
          {' '}
          <strong>{version ? `v${version}` : t.common_unknown()}</strong>
        </SettingNote>
        <SettingNote><UpdateStatus /></SettingNote>
        <SettingNote><LastUpdateCheck savedCheckAt={savedCheckAt} /></SettingNote>
        <div className="mt-1 flex flex-wrap gap-2">
          <UpdateActions />
          <Button
            icon={ExternalLink}
            iconSize={14}
            onClick={() => void openRepository()}
            size={ButtonSize.DEFAULT}
            variant={ButtonVariant.DEFAULT}
          >
            {t.project_open_action()}
          </Button>
        </div>
        <SettingNote>
          <UpdateSource onOpen={() => void openRepository()} repository={repository} />
        </SettingNote>
        {interval && (
          <div className="mt-2 flex max-w-90 flex-col gap-2">
            <FieldLabel>{t.updates_schedule_label()}</FieldLabel>
            <UpdateScheduleSelect
              disabled={saving}
              onChange={(chosen) => editSetting('updateInterval', chosen)}
              value={interval}
            />
          </div>
        )}
      </SectionCard>
    </SettingsCards>
  );
};

export default UpdatesSection;
