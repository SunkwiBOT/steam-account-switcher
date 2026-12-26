import MessageText from '@sunkwi/steam-kit/components/MessageText';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import Input from '@sunkwi/steam-kit/primitives/input';
import {
  inline,
  rich,
  strong,
} from '@sunkwi/steam-kit/utils/messages.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';
import { Check } from 'lucide-react';

import type { AccountDto } from '$bindings/AccountDto';
import { t } from '$i18n/i18n';

import { typeRating, useTypedRating } from '../ranks.store';
import {
  cleanRating,
  formatRating,
  ratingBand,
} from '../ranks.utils';

type RatingFieldPropsType = {
  account: AccountDto;
  highest: number | null;
  onSave: (rating: string) => void;
};

const RatingField = ({
  account: {
    rank: saved,
    steam_id: steamId,
  },
  highest,
  onSave,
}: RatingFieldPropsType) => {
  const rating = useTypedRating(steamId, saved) ?? cleanRating(saved, null);
  const band = rating ? ratingBand(rating) : null;
  const hint = band
    ? [
        ...strong(formatRating(rating)),
        ...inline(` · ${band.name()}`),
      ]
    : t.rank_unranked();

  const save = (): void => onSave(rating);

  return (
    <div className="flex flex-wrap items-center gap-2">
      <Input
        aria-label={t.rank_premier_label()}
        autoComplete="off"
        className="w-35 font-bold tabular-nums"
        inputMode="numeric"
        onChange={(typed) => typeRating({
          saved,
          steamId,
          typed: cleanRating(typed, highest),
        })}
        onEnter={save}
        ref={tooltip(hint)}
        style={{
          color: band?.colour,
        }}
        value={rating}
      />
      <Button icon={Check} onClick={save} size={ButtonSize.DEFAULT} variant={ButtonVariant.PRIMARY}>
        {t.rank_premier_set_action()}
      </Button>
      {highest !== null && (
        <span className="basis-full text-note text-muted-foreground">
          <MessageText
            content={rich(t.rank_premier_placeholder, {
              max: formatRating(String(highest)),
            })}
          />
        </span>
      )}
    </div>
  );
};

export default RatingField;
