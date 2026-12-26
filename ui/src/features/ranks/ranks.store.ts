import { create } from 'zustand';

type RatingDraftType = {
  saved: string;
  steamId: string;
  typed: string;
};

type RanksStoreType = {
  draft: RatingDraftType | null;
};

export const useRanksStore = create<RanksStoreType>(() => ({
  draft: null,
}));

export const typeRating = (draft: RatingDraftType): void => useRanksStore.setState({
  draft,
});

export const useTypedRating = (steamId: string, saved: string): string | null => useRanksStore(({
  draft,
}) => draft?.steamId === steamId && draft.saved === saved ? draft.typed : null);
