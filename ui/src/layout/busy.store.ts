import { create } from 'zustand';

type BusyStoreType = {
  switchingId: string | null;
  text: string | null;
};

export const useBusyStore = create<BusyStoreType>(() => ({
  switchingId: null,
  text: null,
}));

const {
  getState,
  setState,
} = useBusyStore;

const isTaken = ({
  switchingId,
  text,
}: BusyStoreType): boolean => switchingId !== null || text !== null;

export const isBusy = (): boolean => isTaken(getState());

export const useBusy = (): boolean => useBusyStore(isTaken);

export const whileBusy = async <Result>(text: string, action: () => Promise<Result>): Promise<Result> => {
  setState({
    text,
  });

  try {
    return await action();
  } finally {
    setState({
      text: null,
    });
  }
};

export const whileSwitching = async <Result>(
  switchingId: string,
  action: () => Promise<Result>,
): Promise<Result> => {
  setState({
    switchingId,
  });

  try {
    return await action();
  } finally {
    setState({
      switchingId: null,
    });
  }
};
