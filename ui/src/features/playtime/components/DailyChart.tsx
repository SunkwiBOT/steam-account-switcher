import MessageText from '@sunkwi/steam-kit/components/MessageText';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { inline, rich } from '@sunkwi/steam-kit/utils/messages.utils';
import {
  type MouseEvent,
  useEffect,
  useRef,
  useState,
} from 'react';

import type { DailyPointDto } from '$bindings/DailyPointDto';
import { t } from '$i18n/i18n';

import { chartBars, drawChart } from '../chart.utils';
import { formatDay, formatPlaytime } from '../playtime.utils';

const HIT_MARGIN = 2;

type HintType = {
  content: MessageType;
  left: number;
  top: number;
};

const hintAt = (canvas: HTMLCanvasElement, points: readonly DailyPointDto[], clientX: number): HintType | null => {
  const x = clientX - canvas.getBoundingClientRect().left;
  const bars = chartBars(points, {
    height: canvas.clientHeight,
    width: canvas.clientWidth,
  });
  const bar = bars.find((candidate) => {
    const right = candidate.x + candidate.width;

    return x >= candidate.x - HIT_MARGIN && x <= right + HIT_MARGIN;
  });

  return bar
    ? {
        content: rich(t.report_chart_tooltip, {
          date: formatDay(bar.point.day),
          sessions: inline(t.report_sessions_count({
            count: bar.point.sessions,
          })),
          time: formatPlaytime(bar.point.seconds),
        }),
        left: x + 12,
        top: Math.max(6, bar.y - 34),
      }
    : null;
};

type DailyChartPropsType = {
  points: readonly DailyPointDto[];
};

const DailyChart = ({
  points,
}: DailyChartPropsType) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [
    hint,
    setHint,
  ] = useState<HintType | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;

    if (!canvas) {
      return undefined;
    }

    // ! It draws at once: an observer always tells the first size.
    const observer = new ResizeObserver(() => drawChart(canvas, points));

    observer.observe(canvas);

    return () => observer.disconnect();
  }, [
    points,
  ]);

  const hover = ({
    clientX,
    currentTarget,
  }: MouseEvent<HTMLCanvasElement>): void => setHint(hintAt(currentTarget, points, clientX));

  return (
    <div className="relative">
      <canvas
        className="block h-55 w-full rounded-md border bg-field"
        onMouseLeave={() => setHint(null)}
        onMouseMove={hover}
        ref={canvasRef}
      />
      {hint && (
        <div
          className="pointer-events-none absolute inset-x-0 z-5 flex"
          style={{
            top: hint.top,
          }}
        >
          {/* ! This gap gives way first: near the right edge, the hint stays whole. */}
          <span
            style={{
              flexBasis: hint.left,
            }}
          />
          <div className="max-w-full shrink-0 rounded-md border border-border-strong bg-panel px-2 py-1 text-note text-muted-foreground">
            <MessageText content={hint.content} />
          </div>
        </div>
      )}
    </div>
  );
};

export default DailyChart;
