import { currentAppInfo } from '$api/app-info.queries';

import { noteBytes, sanitizeNote } from './note-html.utils';
import { NOTE_SAVE_DELAY_MS } from './notes.constants';

type NoteSaverOptionsType = {
  isFocused: () => boolean;
  onTooLong: (tooLong: boolean) => void;
  read: () => string;
  send: (steamId: string, html: string) => Promise<boolean>;
  show: (html: string) => void;
};

export type NoteSaverType = {
  close: () => void;
  leave: () => void;
  open: (steamId: string, note: string | null) => void;
  schedule: () => void;
};

type LoadedType = {
  html: string;
  note: string;
  steamId: string;
};

const NOTHING: LoadedType = {
  html: '',
  note: '',
  steamId: '',
};

// ! Outlives the editor: a save may still fail once it is closed.
const drafts = new Map<string, string>();

// ! Saves run one after another, whichever editor asks: two in flight could reach the database in
// the wrong order.
let queue: Promise<void> = Promise.resolve();

export const createNoteSaver = ({
  isFocused,
  onTooLong,
  read,
  send,
  show,
}: NoteSaverOptionsType): NoteSaverType => {
  let shown: Omit<LoadedType, 'html'> = NOTHING;
  let loaded = NOTHING;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let pending = 0;
  let queued: string | null = null;
  let failed: string | null = null;
  let closed = false;

  const stopTimer = (): void => {
    if (timer) {
      clearTimeout(timer);
    }

    timer = null;
  };

  const sendNext = async (target: string, html: string): Promise<void> => {
    const saved = await send(target, html);

    pending -= 1;

    if (saved && drafts.get(target) === html) {
      drafts.delete(target);
    }

    if (loaded.steamId === target) {
      if (saved) {
        loaded = {
          html,
          note: html,
          steamId: target,
        };
        failed = null;
      } else {
        failed = html;
        queued = queued === html ? null : queued;
      }
    }

    if (pending === 0) {
      sync();
    }
  };

  const save = (): void => {
    stopTimer();

    const {
      html: known,
      steamId: target,
    } = loaded;

    if (!target || closed) {
      return;
    }

    const html = read();
    const tooLong = noteBytes(html) > currentAppInfo().max_note_bytes;

    onTooLong(tooLong);

    if (html === (queued ?? known)) {
      if (pending === 0) {
        drafts.delete(target);
      }

      return;
    }

    // ! Before anything is sent: an older save that fails later must not replace a newer draft.
    drafts.set(target, html);

    if (tooLong || html === failed) {
      return;
    }

    queued = html;
    pending += 1;
    queue = queue.then(() => sendNext(target, html));
  };

  const schedule = (): void => {
    stopTimer();
    timer = setTimeout(save, NOTE_SAVE_DELAY_MS);
  };

  const sync = (): void => {
    if (closed) {
      return;
    }

    const {
      note,
      steamId,
    } = shown;
    const sameAccount = loaded.steamId === steamId;
    const editing = isFocused() || timer !== null || pending > 0;

    if (sameAccount && (note === loaded.note || editing)) {
      return;
    }

    if (!sameAccount) {
      save();
    }

    show(note);
    loaded = {
      html: read(),
      note,
      steamId,
    };
    queued = null;
    failed = null;
    onTooLong(false);

    const draft = drafts.get(steamId);

    if (draft !== undefined && draft !== loaded.html) {
      show(draft);
      schedule();
    }
  };

  return {
    close: () => {
      save();
      closed = true;
    },
    leave: () => {
      save();
      sync();
    },
    open: (steamId, note) => {
      shown = {
        note: sanitizeNote(note),
        steamId,
      };
      sync();
    },
    schedule,
  };
};
