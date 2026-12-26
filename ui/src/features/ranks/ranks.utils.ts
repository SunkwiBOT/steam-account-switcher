import type { MessagePartType } from '@sunkwi/steam-kit/types/messages.types';
import { plain, strong } from '@sunkwi/steam-kit/utils/messages.utils';

import type { AccountDto } from '$bindings/AccountDto';
import { RankKind } from '$bindings/RankKind';
import { t } from '$i18n/i18n';

import {
  HIGHER_BANDS,
  LOWEST_BAND,
  RANK_ABBREVIATIONS,
  RANK_ICONS,
  RANK_NAMES,
  type RatingBandType,
  UNRANKED,
} from './ranks.constants';

const DIVISION = /^(.+) ([1-5])$/;

export type RankBadgeType = {
  colour: string | null;
  icon: string | null;
  short: MessagePartType[];
  text: string;
};

const read = <Value>(values: Readonly<Record<string, Value>>, key: string | undefined): Value | undefined => (
  key !== undefined && Object.hasOwn(values, key) ? values[key] : undefined
);

const divisionOf = (rank: string): {
  division: string;
  tier: string | undefined;
} => {
  const [
    ,
    tier,
    division,
  ] = DIVISION.exec(rank) ?? [];

  return {
    division: division ?? '',
    tier,
  };
};

const isRanked = (rank: string): boolean => rank !== '' && rank !== UNRANKED;

export const rankLabel = (rank: string): string => {
  if (!isRanked(rank)) {
    return t.rank_unranked();
  }

  const {
    division,
    tier,
  } = divisionOf(rank);
  const tierName = read(RANK_NAMES, tier);

  return read(RANK_NAMES, rank)?.() ?? (tierName
    ? t.rank_division({
        division,
        rank: tierName(),
      })
    : rank);
};

const shortRankLabel = (rank: string): string => {
  const {
    division,
    tier,
  } = divisionOf(rank);
  const abbreviation = read(RANK_ABBREVIATIONS, tier);

  return read(RANK_ABBREVIATIONS, rank) ?? (abbreviation ? `${abbreviation}${division}` : rankLabel(rank));
};

export const rankIconUrl = (template: string, family: string): string | null => (
  read(RANK_ICONS, template)?.includes(family) ? `/ranks/${template}/${family}.png` : null
);

export const ratingBand = (rating: string): RatingBandType => (
  HIGHER_BANDS.find(({
    min,
  }) => Number(rating) >= min) ?? LOWEST_BAND
);

const digitsOf = (value: string): string => value.replace(/\D/g, '');

export const formatRating = (value: string): string => digitsOf(value).replace(/\B(?=(?:\d{3})+(?!\d))/g, ' ');

export const cleanRating = (typed: string, highest: number | null): string => {
  const digits = digitsOf(typed).replace(/^0+(?=\d)/, '');

  return highest !== null && Number(digits) > highest ? String(highest) : digits;
};

export const rankBadge = ({
  rank,
  rank_family: family,
  rank_kind: kind,
  rank_template: template,
}: Pick<AccountDto, 'rank' | 'rank_family' | 'rank_kind' | 'rank_template'>): RankBadgeType | null => {
  if (!isRanked(rank)) {
    return null;
  }

  if (kind === RankKind.RATING) {
    const rating = formatRating(rank);

    return {
      colour: ratingBand(rank).colour,
      icon: null,
      short: strong(rating),
      text: rating,
    };
  }

  return {
    colour: null,
    icon: rankIconUrl(template, family),
    short: plain(shortRankLabel(rank)),
    text: rankLabel(rank),
  };
};
