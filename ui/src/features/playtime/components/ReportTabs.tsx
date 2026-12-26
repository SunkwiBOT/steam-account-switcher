import Tabs, {
  TabsContent,
  TabsList,
  TabsTrigger,
  TabsVariant,
} from '@sunkwi/steam-kit/primitives/tabs';
import type { ComponentType } from 'react';

import type { ReportDto } from '$bindings/ReportDto';
import { t } from '$i18n/i18n';

import { ReportTab } from '../playtime.constants';
import { showReportTab, useReportStore } from '../report.store';
import ReportAccounts from './ReportAccounts';
import ReportDaily from './ReportDaily';
import ReportGames from './ReportGames';
import ReportHistory from './ReportHistory';

type ReportTabsPropsType = {
  report: ReportDto;
};

type TabType = {
  content: ComponentType<ReportTabsPropsType>;
  id: ReportTab;
  label: () => string;
  machineOnly: boolean;
};

const TABS: readonly TabType[] = [
  {
    content: ReportGames,
    id: ReportTab.GAME,
    label: () => t.report_tab_games(),
    machineOnly: false,
  },
  {
    content: ReportAccounts,
    id: ReportTab.ACCOUNT,
    label: () => t.report_tab_accounts(),
    machineOnly: true,
  },
  {
    content: ReportDaily,
    id: ReportTab.DAILY,
    label: () => t.report_tab_daily(),
    machineOnly: false,
  },
  {
    content: ReportHistory,
    id: ReportTab.HISTORY,
    label: () => t.report_tab_history(),
    machineOnly: false,
  },
];

const show = (value: string): void => {
  const tab = TABS.find(({
    id,
  }) => id === value);

  if (tab) {
    showReportTab(tab.id);
  }
};

const ReportTabs = ({
  report,
}: ReportTabsPropsType) => {
  const shown = useReportStore((store) => store.tab);
  const tabs = TABS.filter(({
    machineOnly,
  }) => report.machine || !machineOnly);
  const Content = tabs.find(({
    id,
  }) => id === shown)?.content;

  return (
    <Tabs
      className="contents"
      onValueChange={show}
      orientation="horizontal"
      value={shown}
    >
      <TabsList variant={TabsVariant.SHEET}>
        {tabs.map(({
          id,
          label,
        }) => <TabsTrigger key={id} value={id} variant={TabsVariant.SHEET}>{label()}</TabsTrigger>)}
      </TabsList>
      <TabsContent
        className="min-h-44 flex-auto overflow-auto rounded-b-md border border-t-0 bg-field px-2.5 pb-2.5"
        value={shown}
      >
        {Content && <Content report={report} />}
      </TabsContent>
    </Tabs>
  );
};

export default ReportTabs;
