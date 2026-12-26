import MessageText from '@sunkwi/steam-kit/components/MessageText';
import PanelCard from '@sunkwi/steam-kit/components/PanelCard';
import PanelTitle, { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import ActionRow from '@sunkwi/steam-kit/features/steam-guard/components/ActionRow';
import { useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';
import { LoginPurpose } from '@sunkwi/steam-kit/features/steam-guard/steam-guard.constants';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import Note from '@sunkwi/steam-kit/primitives/note';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import {
  ShieldCheck,
  Smartphone,
  Upload,
} from 'lucide-react';

import { t } from '$i18n/i18n';

type NoAuthenticatorCardPropsType = GuardSlotPropsType;

const NoAuthenticatorCard = ({
  account,
  flow,
}: NoAuthenticatorCardPropsType) => {
  const disabled = useGuardFlow(flow, ({
    busy,
  }) => busy !== null);

  return (
    <PanelCard>
      <PanelTitle icon={ShieldCheck} iconSize={PanelIcon.LARGE}>{t.guard_empty_title()}</PanelTitle>
      <Note>
        <MessageText
          account={account}
          content={rich(t.guard_empty_description, {
            account: account.display_name,
          })}
        />
      </Note>
      <ActionRow>
        <Button
          disabled={disabled}
          icon={Smartphone}
          onClick={() => flow.login.begin(LoginPurpose.LINK)}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.PRIMARY}
        >
          {t.guard_add_action()}
        </Button>
        <Button
          disabled={disabled}
          icon={Upload}
          onClick={flow.importing.begin}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DEFAULT}
        >
          <MessageText
            content={rich(t.guard_import_action, {
              format: '.maFile',
            }, [
              'format',
            ])}
          />
        </Button>
      </ActionRow>
    </PanelCard>
  );
};

export default NoAuthenticatorCard;
