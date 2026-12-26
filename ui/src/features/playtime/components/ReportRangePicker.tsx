import FieldLabel from '@sunkwi/steam-kit/primitives/field-label';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { useId } from 'react';

import { t } from '$i18n/i18n';

import { REPORT_RANGES } from '../playtime.constants';
import { showReportRange, useReportStore } from '../report.store';

const ReportRangePicker = () => {
  const id = useId();
  const range = useReportStore((store) => store.range);

  return (
    <div className="mt-2.5 mb-2 flex items-center gap-2.5">
      <FieldLabel id={id}>{t.report_range_label()}</FieldLabel>
      <div aria-labelledby={id} className="flex" role="group">
        {REPORT_RANGES.map((days) => (
          <button
            aria-pressed={range === days}
            className={cn(
              'border border-r-0 px-3 py-1.25 text-body first:rounded-l-md last:rounded-r-md last:border-r',
              range === days
                ? 'border-primary bg-secondary font-bold text-primary'
                : 'border-border-strong bg-surface text-muted-foreground hover:bg-panel hover:text-bright',
            )}
            key={days}
            onClick={() => showReportRange(days)}
            type="button"
          >
            {t.report_days_count({
              count: days,
            })}
          </button>
        ))}
      </div>
    </div>
  );
};

export default ReportRangePicker;
