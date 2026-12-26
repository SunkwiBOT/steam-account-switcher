import Select from '@sunkwi/steam-kit/components/Select';

import { useCommand } from '$api/commands';
import { useSnapshot } from '$api/snapshot.queries';
import { t } from '$i18n/i18n';

import { installationLabel } from '../installations.utils';

const InstallationSelect = () => {
  const installations = useSnapshot((snapshot) => snapshot.installations) ?? [];
  const selected = useSnapshot((snapshot) => snapshot.selected) ?? 0;
  const {
    isPending: choosing,
    mutate: select,
  } = useCommand('select_installation');

  return (
    <Select
      busy={choosing}
      className="w-auto [&>span:first-child]:truncate"
      disabled={installations.length === 0}
      label={t.installation_label()}
      onChange={(index) => select({
        args: {
          index: Number(index),
        },
      })}
      options={installations.map((installation) => ({
        label: installationLabel(installation),
        value: String(installation.index),
      }))}
      placeholder={t.installation_label()}
      value={String(selected)}
    />
  );
};

export default InstallationSelect;
