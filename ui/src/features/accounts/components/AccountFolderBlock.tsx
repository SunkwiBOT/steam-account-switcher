import { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import Select from '@sunkwi/steam-kit/components/Select';
import { moveToFolder } from '@sunkwi/steam-kit/features/folders/folders.actions';
import { useFolders } from '@sunkwi/steam-kit/features/folders/folders.queries';
import { Folder } from 'lucide-react';

import type { AccountDto } from '$bindings/AccountDto';
import { t } from '$i18n/i18n';

import AccountBlock from './AccountBlock';

const NO_FOLDER = '';

type AccountFolderBlockPropsType = {
  account: Pick<AccountDto, 'folder_id' | 'steam_id'>;
};

const AccountFolderBlock = ({
  account: {
    folder_id: folderId,
    steam_id: steamId,
  },
}: AccountFolderBlockPropsType) => {
  const options = useFolders()
    .filter(({
      system,
    }) => system !== true)
    .map(({
      id,
      name,
    }) => ({
      label: name,
      value: id,
    }));

  return (
    <AccountBlock framed={false} icon={Folder} iconSize={PanelIcon.NORMAL} title={t.folder_label()}>
      <Select
        label={t.folder_label()}
        onChange={(value) => void moveToFolder(steamId, value || null, false)}
        options={[
          {
            label: t.folder_none(),
            value: NO_FOLDER,
          },
          ...options,
        ]}
        placeholder={t.folder_none()}
        value={folderId ?? NO_FOLDER}
      />
    </AccountBlock>
  );
};

export default AccountFolderBlock;
