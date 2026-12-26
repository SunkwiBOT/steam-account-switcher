import GuardDialog from '@sunkwi/steam-kit/features/steam-guard/components/GuardDialog';
import type { GuardSlotsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';

import { TALL_DIALOG } from '$components/common/dialog.styles';

import NoAuthenticatorCard from './NoAuthenticatorCard';

const SLOTS: GuardSlotsType = {
  empty: NoAuthenticatorCard,
};

const SteamGuardDialog = () => <GuardDialog className={TALL_DIALOG} slots={SLOTS} />;

export default SteamGuardDialog;
