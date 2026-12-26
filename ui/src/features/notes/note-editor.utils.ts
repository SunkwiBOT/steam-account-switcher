import { type ChainedCommands, Editor } from '@tiptap/core';
import Paragraph from '@tiptap/extension-paragraph';
import { Color, TextStyle } from '@tiptap/extension-text-style';
import { Placeholder } from '@tiptap/extensions';
import StarterKit from '@tiptap/starter-kit';
import {
  createStore,
  type StoreApi,
  useStore,
} from 'zustand';
import { shallow } from 'zustand/shallow';

import { run } from '$api/commands';
import { t } from '$i18n/i18n';

import { noteColour, sanitizeNote } from './note-html.utils';
import { createNoteSaver, type NoteSaverType } from './note-saver.utils';
import { type NoteColourType, NoteFormat } from './notes.constants';

const PROSE = 'min-h-18 flex-1 px-2.5 py-2 outline-none [&_:is(ul,ol)]:my-0.5 [&_:is(ul,ol)]:list-[revert] [&_:is(ul,ol)]:pl-5 [&_p.is-editor-empty:first-child]:before:pointer-events-none [&_p.is-editor-empty:first-child]:before:float-left [&_p.is-editor-empty:first-child]:before:h-0 [&_p.is-editor-empty:first-child]:before:text-muted-foreground [&_p.is-editor-empty:first-child]:before:content-[attr(data-placeholder)]';

type NoteEditorStateType = {
  colour: NoteColourType | null;
  formats: readonly NoteFormat[];
  tooLong: boolean;
};

type ApplyType = (chain: ChainedCommands) => ChainedCommands;

export type NoteEditorType = {
  format: (apply: ApplyType) => void;
  mount: (host: HTMLElement) => () => void;
  open: (steamId: string, note: string | null) => void;
  state: StoreApi<NoteEditorStateType>;
};

const buildEditor = (element: HTMLElement): Editor => new Editor({
  editorProps: {
    attributes: {
      'aria-label': t.account_notes(),
      'aria-multiline': 'true',
      'class': PROSE,
      'role': 'textbox',
      'spellcheck': 'true',
    },
  },
  element,
  extensions: [
    StarterKit.configure({
      blockquote: false,
      code: false,
      codeBlock: false,
      heading: false,
      horizontalRule: false,
      link: false,
      paragraph: false,
    }),
    // ! Stored notes write their paragraphs as `div`.
    Paragraph.extend({
      parseHTML: () => [
        {
          tag: 'p',
        },
        {
          tag: 'div',
        },
      ],
    }),
    TextStyle,
    Color,
    Placeholder.configure({
      placeholder: () => t.account_notes_placeholder(),
    }),
  ],
});

const buildSaver = (editor: Editor, onTooLong: (tooLong: boolean) => void): NoteSaverType => createNoteSaver({
  isFocused: () => editor.isFocused,
  onTooLong,
  read: () => editor.getText().trim() ? sanitizeNote(editor.getHTML()) : '',
  send: async (steamId, note) => await run('set_account_note', {
    note,
    steamId,
  }) !== null,
  // ! `setContent` lands in the undo history by itself: undoing it would empty the note, then save
  // it empty.
  show: (html) => {
    editor.chain().setMeta('addToHistory', false).setContent(html, {
      emitUpdate: false,
    }).run();
  },
});

export const createNoteEditor = (): NoteEditorType => {
  const state = createStore<NoteEditorStateType>(() => ({
    colour: null,
    formats: [],
    tooLong: false,
  }));
  let current: {
    editor: Editor;
    saver: NoteSaverType;
  } | null = null;

  const followCursor = (editor: Editor): void => {
    const {
      isFocused,
    } = editor;

    const formats = isFocused ? Object.values(NoteFormat).filter((name) => editor.isActive(name)) : [];

    // ! Each key comes here: the same formats must not draw the toolbar again.
    state.setState((known) => ({
      colour: isFocused ? noteColour(editor.getAttributes('textStyle').color) : null,
      formats: shallow(known.formats, formats) ? known.formats : formats,
    }));
  };

  return {
    format: (apply) => {
      if (current) {
        apply(current.editor.chain().focus()).run();
      }
    },
    mount: (host) => {
      const editor = buildEditor(host);
      const saver = buildSaver(editor, (tooLong) => state.setState({
        tooLong,
      }));

      const follow = (): void => {
        if (!editor.isDestroyed) {
          followCursor(editor);
        }
      };

      editor.on('update', saver.schedule);
      editor.on('transaction', follow);
      // ! ProseMirror reports a change of focus in the middle of its own work.
      editor.on('focus', () => queueMicrotask(follow));
      editor.on('blur', () => queueMicrotask(() => {
        follow();
        saver.leave();
      }));
      current = {
        editor,
        saver,
      };

      return () => {
        saver.close();
        editor.destroy();
        current = null;
      };
    },
    open: (steamId, note) => current?.saver.open(steamId, note),
    state,
  };
};

// ! A hook of the module, not one read from the editor: the Compiler gives up on a component that
// calls the latter.
export const useNoteEditor = <Part>(
  {
    state,
  }: NoteEditorType,
  select: (state: NoteEditorStateType) => Part,
): Part => useStore(state, select);
