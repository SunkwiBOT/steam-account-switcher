import AppDialog from '@sunkwi/steam-kit/components/AppDialog';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import {
  DialogFooter,
  DialogHeader,
  DialogSize,
  DialogText,
} from '@sunkwi/steam-kit/primitives/dialog';
import {
  CloudUpload,
  Hourglass,
  Power,
  TriangleAlert,
  X,
} from 'lucide-react';

import { DialogId } from '$constants/dialogs.constants';
import { t } from '$i18n/i18n';

import {
  askToForceSteam,
  forceSteamToClose,
  stopWaitingForSteam,
  useSteamClosingStore,
} from '../steam-closing.store';

const SteamClosingDialog = () => {
  const {
    asking,
  } = useSteamClosingStore();

  if (asking) {
    return (
      <AppDialog
        key="force"
        id={DialogId.STEAM_CLOSING}
        onClose={() => askToForceSteam(false)}
        size={DialogSize.SMALL}
        warningId="steam-closing-warning"
      >
        <DialogHeader icon={TriangleAlert} title={t.steam_closing_force_title()} />
        <DialogText id="steam-closing-warning">{t.steam_closing_force_warning()}</DialogText>
        <DialogFooter>
          <Button
            data-autofocus={true}
            icon={Hourglass}
            onClick={() => askToForceSteam(false)}
            size={ButtonSize.DEFAULT}
            variant={ButtonVariant.DEFAULT}
          >
            {t.steam_closing_keep_waiting()}
          </Button>
          <Button
            icon={Power}
            onClick={() => void forceSteamToClose()}
            size={ButtonSize.DEFAULT}
            variant={ButtonVariant.DESTRUCTIVE}
          >
            {t.steam_closing_force_action()}
          </Button>
        </DialogFooter>
      </AppDialog>
    );
  }

  return (
    <AppDialog
      key="wait"
      id={DialogId.STEAM_CLOSING}
      onClose={() => void stopWaitingForSteam()}
      size={DialogSize.SMALL}
    >
      <DialogHeader busy={true} icon={CloudUpload} title={t.steam_closing_title()} />
      <DialogText>{t.steam_closing_description()}</DialogText>
      <DialogFooter>
        <Button
          data-autofocus={true}
          icon={X}
          onClick={() => void stopWaitingForSteam()}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DEFAULT}
        >
          {t.common_cancel()}
        </Button>
        <Button
          icon={Power}
          onClick={() => askToForceSteam(true)}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DEFAULT}
        >
          {t.steam_closing_force_action()}
        </Button>
      </DialogFooter>
    </AppDialog>
  );
};

export default SteamClosingDialog;
