import { t } from '$i18n/i18n';

export const RANK_ICONS: Readonly<Record<string, readonly string[]>> = {
  'cs2': [
    'distinguished-master-guardian',
    'global-elite',
    'gold-nova-1',
    'gold-nova-2',
    'gold-nova-3',
    'gold-nova-master',
    'legendary-eagle',
    'legendary-eagle-master',
    'master-guardian-1',
    'master-guardian-2',
    'master-guardian-elite',
    'silver-1',
    'silver-2',
    'silver-3',
    'silver-4',
    'silver-elite',
    'silver-elite-master',
    'supreme-master-first-class',
  ],
  'marvel-rivals': [
    'bronze',
    'celestial',
    'diamond',
    'eternity',
    'gold',
    'grandmaster',
    'one-above-all',
    'platinum',
    'silver',
  ],
  'overwatch': [
    'bronze',
    'champion',
    'diamond',
    'emerald',
    'gold',
    'grandmaster',
    'master',
    'platinum',
    'silver',
    'top-500',
  ],
};

export const UNRANKED = 'Unranked';

export const RANK_NAMES: Readonly<Record<string, () => string>> = {
  'Bronze': () => t.rank_bronze(),
  'Celestial': () => t.rank_celestial(),
  'Champion': () => t.rank_champion(),
  'Diamond': () => t.rank_diamond(),
  'Distinguished Master Guardian': () => t.rank_distinguished_master_guardian(),
  'Emerald': () => t.rank_emerald(),
  'Eternity': () => t.rank_eternity(),
  'Global Elite': () => t.rank_global_elite(),
  'Gold': () => t.rank_gold(),
  'Gold Nova I': () => t.rank_gold_nova_i(),
  'Gold Nova II': () => t.rank_gold_nova_ii(),
  'Gold Nova III': () => t.rank_gold_nova_iii(),
  'Gold Nova Master': () => t.rank_gold_nova_master(),
  'Grandmaster': () => t.rank_grandmaster(),
  'Legendary Eagle': () => t.rank_legendary_eagle(),
  'Legendary Eagle Master': () => t.rank_legendary_eagle_master(),
  'Master': () => t.rank_master(),
  'Master Guardian Elite': () => t.rank_master_guardian_elite(),
  'Master Guardian I': () => t.rank_master_guardian_i(),
  'Master Guardian II': () => t.rank_master_guardian_ii(),
  'One Above All': () => t.rank_one_above_all(),
  'Platinum': () => t.rank_platinum(),
  'Silver': () => t.rank_silver(),
  'Silver Elite': () => t.rank_silver_elite(),
  'Silver Elite Master': () => t.rank_silver_elite_master(),
  'Silver I': () => t.rank_silver_i(),
  'Silver II': () => t.rank_silver_ii(),
  'Silver III': () => t.rank_silver_iii(),
  'Silver IV': () => t.rank_silver_iv(),
  'Supreme Master First Class': () => t.rank_supreme_master_first_class(),
  'Top 500': () => t.rank_top_500(),
};

export const RANK_ABBREVIATIONS: Readonly<Record<string, string>> = {
  'Distinguished Master Guardian': 'DMG',
  'Global Elite': 'GE',
  'Gold Nova I': 'GN1',
  'Gold Nova II': 'GN2',
  'Gold Nova III': 'GN3',
  'Gold Nova Master': 'GNM',
  'Grandmaster': 'GM',
  'Legendary Eagle': 'LE',
  'Legendary Eagle Master': 'LEM',
  'Master Guardian Elite': 'MGE',
  'Master Guardian I': 'MG1',
  'Master Guardian II': 'MG2',
  'Silver Elite': 'SE',
  'Silver Elite Master': 'SEM',
  'Silver I': 'S1',
  'Silver II': 'S2',
  'Silver III': 'S3',
  'Silver IV': 'S4',
  'Supreme Master First Class': 'SMFC',
};

export type RatingBandType = {
  colour: string;
  min: number;
  name: () => string;
};

export const LOWEST_BAND: RatingBandType = {
  colour: '#797e86',
  min: 0,
  name: () => t.colour_grey(),
};

// ! The colours Counter-Strike gives to a Premier rating, from the highest.
export const HIGHER_BANDS: readonly RatingBandType[] = [
  {
    colour: '#e6be3f',
    min: 30000,
    name: () => t.colour_gold(),
  },
  {
    colour: '#dd4241',
    min: 25000,
    name: () => t.colour_red(),
  },
  {
    colour: '#dc48a6',
    min: 20000,
    name: () => t.colour_pink(),
  },
  {
    colour: '#8f51f0',
    min: 15000,
    name: () => t.colour_purple(),
  },
  {
    colour: '#3c62f0',
    min: 10000,
    name: () => t.colour_blue(),
  },
  {
    colour: '#5ab4f0',
    min: 5000,
    name: () => t.colour_light_blue(),
  },
];
