// ! For what the user did not ask: the page keeps what it shows when the answer never comes.
export const quietly = async (action: () => Promise<unknown>): Promise<void> => {
  try {
    await action();
  } catch (e: unknown) {
    void e;
  }
};
