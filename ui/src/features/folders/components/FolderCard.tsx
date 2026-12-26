import FolderGlyph from '@sunkwi/steam-kit/components/FolderGlyph';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import FolderContextMenu from '@sunkwi/steam-kit/features/folders/components/FolderContextMenu';
import { openFolder } from '@sunkwi/steam-kit/features/folders/folders.store';
import type { KitFolderType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { tintStyle } from '@sunkwi/steam-kit/utils/folder-style.utils';
import { Lock } from 'lucide-react';

import { CARD } from '$components/common/card.styles';
import CardIcon from '$components/common/CardIcon';
import { t } from '$i18n/i18n';

const ICON_SIZE = 32;
const LOCK_SIZE = 14;

type FolderCardPropsType = {
  folder: KitFolderType;
};

const FolderCard = ({
  folder,
}: FolderCardPropsType) => {
  const {
    account_count: count,
    color,
    id,
    name,
  } = folder;
  const system = folder.system === true;

  return (
    <FolderContextMenu folder={folder}>
      <button
        className={cn(CARD, 'justify-start')}
        data-slot="folder-card"
        data-tooltip={system ? t.guard_saved_folder_open() : t.folder_card_tooltip()}
        onClick={() => openFolder(id)}
        type="button"
      >
        {system && (
          <span
            className="absolute top-2 right-2 inline-flex size-6.5 items-center justify-center rounded-full border border-border-strong bg-panel text-muted-foreground"
            data-tooltip={t.folder_locked_tooltip()}
          >
            <Lock size={LOCK_SIZE} />
          </span>
        )}
        <CardIcon className="text-primary" style={tintStyle(system ? null : color)}>
          <FolderGlyph folder={folder} size={ICON_SIZE} />
        </CardIcon>
        <span className="w-full font-semibold wrap-anywhere text-strong">{name}</span>
        <span className="mt-auto flex h-7.5 w-full items-center justify-center text-caption text-muted-foreground">
          <span>
            <MessageText
              content={t.accounts_count({
                count,
              })}
            />
          </span>
        </span>
      </button>
    </FolderContextMenu>
  );
};

export default FolderCard;
