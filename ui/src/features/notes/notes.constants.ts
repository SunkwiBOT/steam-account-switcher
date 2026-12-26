export const NOTE_SAVE_DELAY_MS = 700;

export const MIN_NOTE_HEIGHT = 74;

export const NOTE_GREY = '#8f98a0';

export const NOTE_COLOURS = [
  '#f43f5e',
  '#f97316',
  '#f59e0b',
  '#84cc16',
  '#10b981',
  '#06b6d4',
  '#3b82f6',
  '#8b5cf6',
  '#ec4899',
  NOTE_GREY,
] as const;

export type NoteColourType = (typeof NOTE_COLOURS)[number];

// ! The names of TipTap's own extensions.
export enum NoteFormat {
  BOLD = 'bold',
  BULLET_LIST = 'bulletList',
  ITALIC = 'italic',
  STRIKE = 'strike',
  UNDERLINE = 'underline',
}
