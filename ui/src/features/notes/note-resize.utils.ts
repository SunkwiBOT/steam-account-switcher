import { MIN_NOTE_HEIGHT } from './notes.constants';

const MAIN_BUTTON = 0;

type ResizeType = {
  button: number;
  clientY: number;
  grip: HTMLElement;
  pointerId: number;
};

// ! WebKitGTK does not offer CSS `resize` on this editor.
export const followResize = (
  box: HTMLElement,
  {
    button,
    clientY: start,
    grip,
    pointerId,
  }: ResizeType,
  onHeight: (height: number) => void,
): void => {
  if (button !== MAIN_BUTTON) {
    return;
  }

  const {
    height,
  } = box.getBoundingClientRect();
  const released = new AbortController();
  const {
    signal,
  } = released;

  const stop = (): void => released.abort();

  grip.setPointerCapture(pointerId);
  grip.addEventListener('pointermove', ({
    clientY,
  }) => onHeight(Math.max(MIN_NOTE_HEIGHT, Math.round(height + clientY - start))), {
    signal,
  });
  grip.addEventListener('pointerup', stop, {
    signal,
  });
  grip.addEventListener('pointercancel', stop, {
    signal,
  });
};
