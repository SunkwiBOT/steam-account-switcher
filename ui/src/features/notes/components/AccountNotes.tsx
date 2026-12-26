import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import {
  type PointerEvent,
  useEffect,
  useRef,
  useState,
} from 'react';

import { t } from '$i18n/i18n';

import { createNoteEditor, useNoteEditor } from '../note-editor.utils';
import { followResize } from '../note-resize.utils';
import NoteToolbar from './NoteToolbar';

type AccountNotesPropsType = {
  note: string | null;
  steamId: string;
};

const AccountNotes = ({
  note,
  steamId,
}: AccountNotesPropsType) => {
  const boxRef = useRef<HTMLDivElement>(null);
  const [
    editor,
  ] = useState(createNoteEditor);
  const [
    height,
    setHeight,
  ] = useState<number | null>(null);
  const {
    mount,
    open,
  } = editor;
  const tooLong = useNoteEditor(editor, (state) => state.tooLong);

  useEffect(() => boxRef.current ? mount(boxRef.current) : undefined, [
    mount,
  ]);

  useEffect(() => open(steamId, note), [
    note,
    open,
    steamId,
  ]);

  const resize = (event: PointerEvent<HTMLElement>): void => {
    event.preventDefault();

    if (boxRef.current) {
      followResize(boxRef.current, {
        button: event.button,
        clientY: event.clientY,
        grip: event.currentTarget,
        pointerId: event.pointerId,
      }, setHeight);
    }
  };

  return (
    <div className="flex flex-col gap-1.5">
      <NoteToolbar editor={editor} />
      <div className="relative">
        <div
          className={cn(
            'flex min-h-18.5 cursor-text flex-col overflow-auto rounded-md border border-border-strong bg-field text-body/prose wrap-anywhere whitespace-pre-wrap text-strong focus-within:border-primary focus-within:inset-ring-1 focus-within:inset-ring-ring',
            tooLong && 'border-destructive-border focus-within:border-destructive-border',
          )}
          ref={boxRef}
          style={{
            height: height ?? undefined,
          }}
        />
        <span
          aria-hidden="true"
          className="absolute right-0.5 bottom-0.5 size-3.5 cursor-ns-resize touch-none bg-grip text-border-strong hover:text-primary"
          onDoubleClick={() => setHeight(null)}
          onPointerDown={resize}
        />
      </div>
      {tooLong && <p className="text-note text-error-foreground" role="alert">{t.error_note_too_long()}</p>}
    </div>
  );
};

export default AccountNotes;
