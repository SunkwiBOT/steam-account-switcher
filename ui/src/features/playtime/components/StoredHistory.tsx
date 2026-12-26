import MessageText from '@sunkwi/steam-kit/components/MessageText';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { inline, rich } from '@sunkwi/steam-kit/utils/messages.utils';

import type { TrackingHistoryDto } from '$bindings/TrackingHistoryDto';
import { installationLabel } from '$features/installations/installations.utils';
import { t } from '$i18n/i18n';

type StoredHistoryPropsType = {
  histories: readonly TrackingHistoryDto[];
};

const describe = ({
  account_count: count,
  installation,
}: TrackingHistoryDto): MessageType => {
  const accounts = inline(t.accounts_count({
    count,
  }));

  return installation
    ? rich(t.playtime_installation_history, {
        accounts,
        installation: installationLabel(installation),
      })
    : rich(t.playtime_removed_installation_history, {
        accounts,
      });
};

const StoredHistory = ({
  histories,
}: StoredHistoryPropsType) => histories.length === 0
  ? <SettingNote><MessageText content={t.playtime_no_installation()} /></SettingNote>
  : histories.map((history, index) => (
      // ! Nothing tells two removed installations apart.
      <SettingNote key={history.installation?.root ?? `stored-${index}`}>
        <MessageText content={describe(history)} />
      </SettingNote>
    ));

export default StoredHistory;
