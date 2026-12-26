import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';

import type { RankBadgeType } from '../ranks.utils';

type RankBadgePropsType = {
  alone: boolean;
  badge: RankBadgeType;
};

const RankBadge = ({
  alone,
  badge: {
    colour,
    icon,
    short,
    text,
  },
}: RankBadgePropsType) => (
  <span
    className={cn(
      'flex min-w-0 items-center gap-0.5 whitespace-nowrap text-foreground value-inherit',
      alone ? 'mx-auto justify-center' : 'ml-auto flex-auto justify-end',
    )}
    data-tooltip={text}
  >
    {icon && <img alt="" className="size-7.5 object-contain" src={icon} />}
    <span
      className="overflow-hidden text-ellipsis"
      style={{
        color: colour ?? undefined,
      }}
    >
      <MessageText content={short} />
    </span>
  </span>
);

export default RankBadge;
