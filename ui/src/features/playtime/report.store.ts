import { closeDialog, openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { create } from 'zustand';

import { run } from '$api/commands';
import { invoke } from '$api/transport';
import type { ReportDto } from '$bindings/ReportDto';
import { DialogId } from '$constants/dialogs.constants';

import { ReportRange, ReportTab } from './playtime.constants';
import { isTrackingEnabled } from './playtime.queries';

const RETRY_MS = 30_000;

export const MACHINE = 'machine';

type ReportStoreType = {
  loadingId: string | null;
  range: ReportRange;
  report: ReportDto | null;
  tab: ReportTab;
};

export const useReportStore = create<ReportStoreType>(() => ({
  loadingId: null,
  range: ReportRange.MONTH,
  report: null,
  tab: ReportTab.GAME,
}));

const {
  getState,
  setState,
} = useReportStore;

let retryAt = 0;

let refreshing = false;

const openReport = async (id: string, load: () => Promise<ReportDto | null>): Promise<void> => {
  if (!isTrackingEnabled() || getState().loadingId !== null) {
    return;
  }

  setState({
    loadingId: id,
  });

  const report = await load();

  setState({
    loadingId: null,
  });

  if (report && isTrackingEnabled()) {
    retryAt = 0;
    setState({
      range: ReportRange.MONTH,
      report,
      tab: ReportTab.GAME,
    });
    openDialog(DialogId.REPORT);
  }
};

export const openMachineReport = (): Promise<void> => openReport(MACHINE, () => run('machine_report'));

export const openAccountReport = (steamId: string): Promise<void> => openReport(steamId, () => run('account_report', {
  steamId,
}));

export const closeReport = (): void => {
  closeDialog(DialogId.REPORT);
  setState({
    report: null,
  });
};

export const closeUntrackedReport = (): void => {
  if (getState().report && !isTrackingEnabled()) {
    closeReport();
  }
};

export const showReportTab = (tab: ReportTab): void => setState({
  tab,
});

export const showReportRange = (range: ReportRange): void => setState({
  range,
});

// ! Another report may be open when the answer comes. After a
// failure the next tries wait: a tick comes every second.
export const refreshReport = async (): Promise<void> => {
  const {
    report,
  } = getState();

  if (!report || !isTrackingEnabled() || refreshing || Date.now() < retryAt) {
    return;
  }

  refreshing = true;

  try {
    const next = report.machine
      ? await invoke('machine_report')
      : await invoke('account_report', {
          steamId: report.account_id ?? '',
        });

    if (getState().report === report && isTrackingEnabled()) {
      retryAt = 0;
      setState({
        report: next,
      });
    }
  } catch (e: unknown) {
    void e;

    if (getState().report === report) {
      retryAt = Date.now() + RETRY_MS;
    }
  } finally {
    refreshing = false;
  }
};
