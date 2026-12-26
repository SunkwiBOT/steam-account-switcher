import type { DailyPointDto } from '$bindings/DailyPointDto';
import { t } from '$i18n/i18n';
import { currentLocale } from '$i18n/locale.store';

import { formatPlaytime } from './playtime.utils';

const PADDING = {
  bottom: 26,
  left: 54,
  right: 14,
  top: 14,
};
const STEPS = 4;
const MINUTE = 60;
const HOUR = 60 * MINUTE;
const HALF_HOUR = 30 * MINUTE;
const BAR_GAP = 3;
const MAX_BAR_WIDTH = 26;
const MIN_BAR_WIDTH = 2;
const DATE_LABELS = 8;
const FONT_SIZE = '11px';

type CanvasSizeType = {
  height: number;
  width: number;
};

type ChartBarType = {
  height: number;
  point: DailyPointDto;
  width: number;
  x: number;
  y: number;
};

// ! Whole minutes, or half hours for longer steps: the
// labels, rounded to those units, never read the same twice.
export const axisMax = (seconds: readonly number[]): number => {
  const step = Math.max(0, ...seconds) / STEPS;
  const unit = step > HALF_HOUR ? HALF_HOUR : MINUTE;

  return Math.max(1, Math.ceil(step / unit)) * unit * STEPS;
};

export const axisLabel = (seconds: number): string => {
  if (seconds <= 0) {
    return '0';
  }

  if (seconds < HOUR) {
    return formatPlaytime(seconds);
  }

  return t.duration_hours({
    hours: new Intl.NumberFormat(currentLocale(), {
      maximumFractionDigits: 1,
    }).format(seconds / HOUR),
  });
};

const slotWidth = (points: readonly DailyPointDto[], width: number): number => {
  const plotWidth = width - PADDING.left - PADDING.right;

  return plotWidth / Math.max(1, points.length);
};

export const chartBars = (points: readonly DailyPointDto[], {
  height: canvasHeight,
  width,
}: CanvasSizeType): ChartBarType[] => {
  const max = axisMax(points.map(({
    seconds,
  }) => seconds));
  const slot = slotWidth(points, width);
  const barWidth = Math.max(MIN_BAR_WIDTH, Math.min(MAX_BAR_WIDTH, slot - BAR_GAP));
  const bottom = canvasHeight - PADDING.bottom;

  return points.map((point, index) => {
    const height = point.seconds / max * (bottom - PADDING.top);

    return {
      height,
      point,
      width: barWidth,
      x: PADDING.left + index * slot + (slot - barWidth) / 2,
      y: bottom - height,
    };
  });
};

type DrawingType = CanvasSizeType & {
  colour: (name: string) => string;
  context: CanvasRenderingContext2D;
  points: readonly DailyPointDto[];
};

const drawGrid = ({
  colour,
  context,
  height,
  points,
  width,
}: DrawingType): void => {
  const bottom = height - PADDING.bottom;
  const max = axisMax(points.map(({
    seconds,
  }) => seconds));

  context.strokeStyle = colour('--grid');
  context.fillStyle = colour('--muted');
  context.textAlign = 'right';
  context.textBaseline = 'middle';

  for (let step = 0; step <= STEPS; step += 1) {
    const y = bottom - (bottom - PADDING.top) / STEPS * step;

    context.beginPath();
    context.moveTo(PADDING.left, y);
    context.lineTo(width - PADDING.right, y);
    context.stroke();
    context.fillText(axisLabel(max / STEPS * step), PADDING.left - 8, y);
  }
};

const drawBars = ({
  colour,
  context,
  height,
  points,
  width,
}: DrawingType): void => {
  const bars = chartBars(points, {
    height,
    width,
  });

  for (const bar of bars) {
    context.fillStyle = colour(bar.point.seconds > 0 ? '--accent' : '--panel');
    context.fillRect(bar.x, bar.y, bar.width, Math.max(1, bar.height));
  }
};

const drawDates = ({
  colour,
  context,
  height,
  points,
  width,
}: DrawingType): void => {
  const every = Math.max(1, Math.ceil(points.length / DATE_LABELS));
  const slot = slotWidth(points, width);
  const top = height - PADDING.bottom + 6;
  const format = new Intl.DateTimeFormat(currentLocale(), {
    day: '2-digit',
    month: '2-digit',
  });

  context.fillStyle = colour('--muted');
  context.textAlign = 'center';
  context.textBaseline = 'top';

  points.forEach(({
    day,
  }, index) => {
    if (index % every === 0) {
      context.fillText(format.format(new Date(`${day}T12:00:00`)), PADDING.left + (index + 0.5) * slot, top);
    }
  });
};

export const drawChart = (canvas: HTMLCanvasElement, points: readonly DailyPointDto[]): void => {
  const context = canvas.getContext('2d');
  const {
    clientHeight: height,
    clientWidth: width,
  } = canvas;
  const ratio = window.devicePixelRatio;

  canvas.width = width * ratio;
  canvas.height = height * ratio;

  if (!context) {
    return;
  }

  const theme = getComputedStyle(canvas);
  const drawing: DrawingType = {
    colour: (name) => theme.getPropertyValue(name),
    context,
    height,
    points,
    width,
  };

  context.scale(ratio, ratio);
  context.fillStyle = drawing.colour('--base');
  context.fillRect(0, 0, width, height);
  context.font = `${FONT_SIZE} ${theme.fontFamily}`;
  drawGrid(drawing);
  drawBars(drawing);
  drawDates(drawing);
};
