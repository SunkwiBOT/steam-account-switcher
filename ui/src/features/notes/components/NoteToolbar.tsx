import {
  Bold,
  Italic,
  List,
  type LucideIcon,
  RemoveFormatting,
  Strikethrough,
  Underline,
} from 'lucide-react';

import { t } from '$i18n/i18n';

import { type NoteEditorType, useNoteEditor } from '../note-editor.utils';
import { NOTE_COLOURS, NoteFormat } from '../notes.constants';
import NoteColourButton from './NoteColourButton';
import NoteFormatButton from './NoteFormatButton';

type FormatType = {
  apply: Parameters<NoteEditorType['format']>[0];
  icon: LucideIcon;
  label: () => string;
  name: NoteFormat;
};

const FORMATS: readonly FormatType[] = [
  {
    apply: (chain) => chain.toggleBold(),
    icon: Bold,
    label: () => t.notes_bold(),
    name: NoteFormat.BOLD,
  },
  {
    apply: (chain) => chain.toggleItalic(),
    icon: Italic,
    label: () => t.notes_italic(),
    name: NoteFormat.ITALIC,
  },
  {
    apply: (chain) => chain.toggleUnderline(),
    icon: Underline,
    label: () => t.notes_underline(),
    name: NoteFormat.UNDERLINE,
  },
  {
    apply: (chain) => chain.toggleStrike(),
    icon: Strikethrough,
    label: () => t.notes_strikethrough(),
    name: NoteFormat.STRIKE,
  },
  {
    apply: (chain) => chain.toggleBulletList(),
    icon: List,
    label: () => t.notes_list(),
    name: NoteFormat.BULLET_LIST,
  },
];

const SEPARATOR = <span className="mx-1 h-4.5 w-px bg-border" />;

type NoteToolbarPropsType = {
  editor: NoteEditorType;
};

const NoteToolbar = ({
  editor,
}: NoteToolbarPropsType) => {
  const {
    format,
  } = editor;
  const active = useNoteEditor(editor, (state) => state.colour);
  const formats = useNoteEditor(editor, (state) => state.formats);

  return (
    <div aria-label={t.account_notes()} className="flex flex-wrap items-center gap-1" role="toolbar">
      {FORMATS.map(({
        apply,
        icon,
        label,
        name,
      }) => (
        <NoteFormatButton
          active={formats.includes(name)}
          icon={icon}
          key={name}
          label={label()}
          onClick={() => format(apply)}
        />
      ))}
      {SEPARATOR}
      {NOTE_COLOURS.map((colour) => (
        <NoteColourButton
          active={active === colour}
          colour={colour}
          key={colour}
          onClick={() => format((chain) => active === colour ? chain.unsetColor() : chain.setColor(colour))}
        />
      ))}
      {SEPARATOR}
      <NoteFormatButton
        icon={RemoveFormatting}
        label={t.notes_clear_format()}
        onClick={() => format((chain) => chain.unsetAllMarks())}
      />
    </div>
  );
};

export default NoteToolbar;
