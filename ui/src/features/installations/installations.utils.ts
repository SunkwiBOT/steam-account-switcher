import type { MessagePartType } from '@sunkwi/steam-kit/types/messages.types';
import {
  inline,
  messageText,
  rich,
  strong,
} from '@sunkwi/steam-kit/utils/messages.utils';

import type { InstallationSettingDto } from '$bindings/InstallationSettingDto';
import { InstallKind } from '$bindings/InstallKind';
import type { SnapshotDto } from '$bindings/SnapshotDto';
import { t } from '$i18n/i18n';

const KINDS: Readonly<Record<InstallKind, () => string>> = {
  [InstallKind.FLATPAK]: () => 'Flatpak',
  [InstallKind.NATIVE]: () => t.installation_native(),
  [InstallKind.SNAP]: () => 'Snap',
  [InstallKind.WINDOWS]: () => 'Windows',
};

export const installationParts = ({
  kind,
  root,
}: Pick<InstallationSettingDto, 'kind' | 'root'>): MessagePartType[] => kind === null
  ? strong(root)
  : rich(t.installation_option, {
      kind: inline(KINDS[kind]()),
      root,
    });

export const installationLabel = (
  installation: Pick<InstallationSettingDto, 'kind' | 'root'>,
): string => messageText(installationParts(installation));

export const selectedRoot = ({
  installations,
  selected,
}: Pick<SnapshotDto, 'installations' | 'selected'>): string | undefined => installations.find(({
  index,
}) => index === selected)?.root;
