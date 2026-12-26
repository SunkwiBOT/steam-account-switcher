import DropdownMenu, {
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@sunkwi/steam-kit/primitives/dropdown-menu';
import { ChevronDown } from 'lucide-react';
import { useId } from 'react';

import type { AccountDto } from '$bindings/AccountDto';
import type { RankTemplateDto } from '$bindings/RankTemplateDto';
import { t } from '$i18n/i18n';

import { rankIconUrl, rankLabel } from '../ranks.utils';

type RankSelectPropsType = {
  account: AccountDto;
  onChange: (rank: string) => void;
  template: RankTemplateDto;
};

const RankSelect = ({
  account: {
    rank,
    rank_family: family,
  },
  onChange,
  template: {
    id: templateId,
    ranks,
  },
}: RankSelectPropsType) => {
  const id = useId();
  const icon = rankIconUrl(templateId, family);

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        aria-labelledby={`${id}-label ${id}-value`}
        className="flex w-full items-center gap-2.5 rounded-lg border border-border-strong bg-field px-3 py-2 text-left text-body text-strong hover:border-primary hover:text-bright data-open:border-primary data-open:text-bright"
      >
        {icon && <img alt="" className="size-6.5 object-contain" src={icon} />}
        <span id={`${id}-value`}>{rankLabel(rank)}</span>
        <span hidden={true} id={`${id}-label`}>{t.rank_label()}</span>
        <ChevronDown className="ml-auto text-muted-foreground" size={14} />
      </DropdownMenuTrigger>
      <DropdownMenuContent>
        <DropdownMenuRadioGroup onValueChange={onChange} value={rank}>
          {ranks.map(({
            family: rankFamily,
            value,
          }) => {
            const url = rankIconUrl(templateId, rankFamily);

            return (
              <DropdownMenuRadioItem key={value} value={value}>
                {url && <img alt="" className="size-4.5 object-contain" src={url} />}
                {rankLabel(value)}
              </DropdownMenuRadioItem>
            );
          })}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
};

export default RankSelect;
