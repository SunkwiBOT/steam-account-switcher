import FormError from '@sunkwi/steam-kit/components/FormError';
import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { Timer, Trash2 } from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import DatabasePath from '$features/playtime/components/DatabasePath';
import StoredHistory from '$features/playtime/components/StoredHistory';
import { clearPlaytime } from '$features/playtime/playtime.actions';
import { t } from '$i18n/i18n';
import { errorMessage } from '$utils/errors.utils';

import { useSetting, useSettingsState } from '../settings-draft.store';
import SettingSwitch from './SettingSwitch';

const PlaytimeSection = () => {
  const settings = useSnapshot((snapshot) => snapshot.settings);
  const problem = useSnapshot((snapshot) => snapshot.playtime_error) ?? null;
  const histories = settings?.tracking_history ?? [];
  const tracked = useSetting('trackingEnabled') !== false;
  const {
    saving,
  } = useSettingsState();

  return (
    <SectionCard icon={Timer} title={t.playtime_title()}>
      <SettingSwitch inverted={false} label={t.playtime_tracking_label()} name="trackingEnabled" />
      <SettingNote>
        {tracked ? t.playtime_tracking_enabled_description() : t.playtime_tracking_disabled_description()}
      </SettingNote>
      <FormError message={problem && errorMessage(problem)} />
      <DatabasePath path={settings?.database_path ?? ''} />
      <StoredHistory histories={histories} />
      <SettingNote>{t.playtime_local_data_description()}</SettingNote>
      <div className="mt-1 flex flex-wrap gap-2">
        <Button
          disabled={saving || (!problem && histories.every((history) => history.account_count === 0))}
          icon={Trash2}
          onClick={clearPlaytime}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DESTRUCTIVE}
        >
          {t.playtime_clear_action()}
        </Button>
      </div>
    </SectionCard>
  );
};

export default PlaytimeSection;
