import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { inline, rich } from '@sunkwi/steam-kit/utils/messages.utils';

import type { AccountDto } from '$bindings/AccountDto';
import { t } from '$i18n/i18n';
import { currentLocale } from '$i18n/locale.store';

export const formatPlaytime = (seconds: number): string => {
  const total = Math.max(0, Math.floor(seconds));

  if (total < 60) {
    return total === 0 ? t.duration_zero() : t.duration_less_minute();
  }

  const allMinutes = Math.floor(total / 60);
  const hours = Math.floor(allMinutes / 60);
  const minutes = allMinutes % 60;

  if (hours === 0) {
    return t.duration_minutes({
      minutes,
    });
  }

  return minutes === 0
    ? t.duration_hours({
        hours,
      })
    : t.duration_hours_minutes({
        hours,
        minutes,
      });
};

export const playtimeTooltip = ({
  playtime_seconds: seconds,
  session_count: count,
}: Pick<AccountDto, 'playtime_seconds' | 'session_count'>): MessageType => count === 0
  ? t.playtime_empty()
  : rich(t.playtime_details, {
      sessions: inline(t.report_sessions_count({
        count,
      })),
      time: formatPlaytime(seconds),
    });

// ! Noon, so that no time zone moves it to the day before or after.
export const formatDay = (day: string): string => new Intl.DateTimeFormat(currentLocale(), {
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
}).format(new Date(`${day}T12:00:00`));
