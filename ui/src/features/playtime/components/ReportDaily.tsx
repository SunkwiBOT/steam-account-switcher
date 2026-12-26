import { strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { ReportDto } from '$bindings/ReportDto';
import { t } from '$i18n/i18n';

import { ReportColumn, ReportColumnFit } from '../playtime.constants';
import { formatDay } from '../playtime.utils';
import { useReportStore } from '../report.store';
import { playtimeColumn, sessionsColumn } from '../report-columns.utils';
import DailyChart from './DailyChart';
import ReportRangePicker from './ReportRangePicker';
import ReportTable from './ReportTable';

type ReportDailyPropsType = {
  report: ReportDto;
};

const ReportDaily = ({
  report,
}: ReportDailyPropsType) => {
  const range = useReportStore((store) => store.range);
  const points = report.daily.slice(-range);

  return (
    <div className="flex min-h-65 flex-col gap-2 pt-2.5">
      <ReportRangePicker />
      <DailyChart points={points} />
      <ReportTable
        columns={[
          {
            fit: ReportColumnFit.VALUE,
            id: ReportColumn.DATE,
            label: t.report_date_label(),
            text: (point) => strong(formatDay(point.day)),
          },
          sessionsColumn(),
          playtimeColumn(),
        ]}
        empty={t.report_daily_empty()}
        idOf={(point) => point.day}
        rows={points.toReversed()}
      />
    </div>
  );
};

export default ReportDaily;
