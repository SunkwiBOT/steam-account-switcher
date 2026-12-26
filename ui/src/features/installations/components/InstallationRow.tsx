import MessageText from '@sunkwi/steam-kit/components/MessageText';
import Badge, { BadgeVariant } from '@sunkwi/steam-kit/primitives/badge';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { strong } from '@sunkwi/steam-kit/utils/messages.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';
import {
  Eye,
  EyeOff,
  Trash2,
} from 'lucide-react';

import { useCommand } from '$api/commands';
import type { InstallationSettingDto } from '$bindings/InstallationSettingDto';
import { t } from '$i18n/i18n';
import { errorMessage } from '$utils/errors.utils';

import { removeInstallation } from '../installations.actions';
import { installationParts } from '../installations.utils';

type InstallationRowPropsType = {
  entry: InstallationSettingDto;
};

const InstallationRow = ({
  entry,
}: InstallationRowPropsType) => {
  const {
    custom,
    error,
    hidden,
    root,
  } = entry;
  const {
    isPending: toggling,
    mutate: hide,
  } = useCommand('set_installation_hidden');

  return (
    <div className="flex items-center gap-2 rounded-md px-1.5 py-1.25 hover:bg-surface-hover">
      <div className="min-w-0 flex-auto">
        <div
          className={cn('truncate', hidden && 'text-muted-foreground line-through value-inherit [&_strong]:font-normal')}
          data-slot={hidden ? 'hidden-label' : undefined}
          ref={tooltip(strong(root))}
        >
          <MessageText content={installationParts(entry)} />
        </div>
        {error && <p className="text-caption text-caution"><MessageText content={errorMessage(error)} /></p>}
      </div>
      {custom && <Badge variant={BadgeVariant.SUCCESS}>{t.installation_custom()}</Badge>}
      {hidden && <Badge variant={BadgeVariant.CAUTION}>{t.installation_hidden()}</Badge>}
      {custom
        ? (
            <Button
              icon={Trash2}
              onClick={() => removeInstallation(entry)}
              size={ButtonSize.SMALL}
              variant={ButtonVariant.DESTRUCTIVE}
            >
              {t.common_remove()}
            </Button>
          )
        : (
            <Button
              busy={toggling}
              busyLabel={hidden ? t.common_showing() : t.common_hiding()}
              icon={hidden ? Eye : EyeOff}
              onClick={() => hide({
                args: {
                  hidden: !hidden,
                  root,
                },
              })}
              size={ButtonSize.SMALL}
              variant={ButtonVariant.DEFAULT}
            >
              {hidden ? t.common_show() : t.common_hide()}
            </Button>
          )}
    </div>
  );
};

export default InstallationRow;
