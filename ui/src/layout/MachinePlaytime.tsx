import AsyncIcon from '@sunkwi/steam-kit/primitives/async-icon';
import { Monitor } from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import { useTrackingEnabled } from '$features/playtime/playtime.queries';
import { formatPlaytime } from '$features/playtime/playtime.utils';
import {
  MACHINE,
  openMachineReport,
  useReportStore,
} from '$features/playtime/report.store';
import { t } from '$i18n/i18n';

const MachinePlaytime = () => {
  const tracked = useTrackingEnabled();
  const installed = useSnapshot(({
    installations,
  }) => installations.length > 0) === true;
  const seconds = useSnapshot((snapshot) => snapshot.machine_seconds) ?? 0;
  const loadingId = useReportStore((store) => store.loadingId);
  const loading = loadingId === MACHINE;

  if (!tracked) {
    return null;
  }

  return (
    <button
      aria-busy={loading}
      className="ml-auto inline-flex min-h-6.5 items-center gap-1.5 rounded-md border border-transparent px-1.75 py-1 text-note font-bold whitespace-nowrap text-positive hover:border-border-strong hover:bg-surface-hover-deep hover:text-success-emphasis disabled:text-disabled-foreground"
      data-slot="state-button"
      disabled={!installed || loadingId !== null}
      onClick={() => void openMachineReport()}
      type="button"
    >
      <AsyncIcon busy={loading} icon={Monitor} size={14} />
      <span>
        {loading
          ? t.playtime_loading()
          : (
              <>
                {`${t.footer_playtime_label()} `}
                <strong>{formatPlaytime(seconds)}</strong>
              </>
            )}
      </span>
    </button>
  );
};

export default MachinePlaytime;
