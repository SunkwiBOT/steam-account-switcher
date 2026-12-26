import SharedVaultSection from '@sunkwi/steam-kit/features/settings/components/VaultSection';

import { useVaultLockSetting } from '../settings-draft.store';

const VaultSection = () => <SharedVaultSection lock={useVaultLockSetting()} />;

export default VaultSection;
