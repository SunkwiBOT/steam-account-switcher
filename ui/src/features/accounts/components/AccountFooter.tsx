import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';

import type { AccountDto } from '$bindings/AccountDto';
import { formatPlaytime, playtimeTooltip } from '$features/playtime/playtime.utils';
import RankBadge from '$features/ranks/components/RankBadge';
import { rankBadge } from '$features/ranks/ranks.utils';

type AccountFooterPropsType = {
  account: AccountDto;
  tracked: boolean;
};

const AccountFooter = ({
  account,
  tracked,
}: AccountFooterPropsType) => {
  const badge = rankBadge(account);

  return (
    <div className="mt-auto flex h-7.5 w-full items-center gap-1.5 text-caption text-muted-foreground">
      {tracked && (
        <span className="whitespace-nowrap text-primary value-inherit" ref={tooltip(playtimeTooltip(account))}>
          <strong>{formatPlaytime(account.playtime_seconds)}</strong>
        </span>
      )}
      {badge && <RankBadge alone={!tracked} badge={badge} />}
    </div>
  );
};

export default AccountFooter;
