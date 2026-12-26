import { NOTE_COLOURS, type NoteColourType } from './notes.constants';

// ! The backend refuses any other markup: the two must stay in step.
const SIMPLE_TAGS: ReadonlyMap<string, string> = new Map([
  [
    'B',
    'b',
  ],
  [
    'DIV',
    'div',
  ],
  [
    'EM',
    'i',
  ],
  [
    'I',
    'i',
  ],
  [
    'LI',
    'li',
  ],
  [
    'OL',
    'ol',
  ],
  [
    'P',
    'div',
  ],
  [
    'S',
    's',
  ],
  [
    'STRONG',
    'b',
  ],
  [
    'U',
    'u',
  ],
  [
    'UL',
    'ul',
  ],
]);

const DROPPED_TAGS: ReadonlySet<string> = new Set([
  'NOSCRIPT',
  'SCRIPT',
  'STYLE',
  'TEMPLATE',
]);

export const noteBytes = (html: string): number => new TextEncoder().encode(html).length;

const escapeText = (value: string): string => value
  .replaceAll('&', '&amp;')
  .replaceAll('<', '&lt;')
  .replaceAll('>', '&gt;');

const hexPair = (channel: string): string => Math.min(255, Number(channel)).toString(16).padStart(2, '0');

const toHex = (value: string): string | null => {
  const text = value.trim().toLowerCase();

  if (/^#[\da-f]{6}$/.test(text)) {
    return text;
  }

  if (/^#[\da-f]{3}$/.test(text)) {
    return `#${[
      ...text.slice(1),
    ].map((digit) => digit + digit).join('')}`;
  }

  const channels = /^rgba?\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})/.exec(text)?.slice(1);

  return channels ? `#${channels.map((channel) => hexPair(channel)).join('')}` : null;
};

export const noteColour = (value: unknown): NoteColourType | null => {
  const hex = typeof value === 'string' ? toHex(value) : null;

  return NOTE_COLOURS.find((colour) => colour === hex) ?? null;
};

const colourOf = (element: Element): string | null => (
  element instanceof HTMLElement && element.style.color ? toHex(element.style.color) : null
);

const serialize = (node: Node, colour: string | null): string => {
  if (node.nodeType === Node.TEXT_NODE) {
    const text = escapeText(node.textContent ?? '');

    return colour && text ? `<span style="color:${colour}">${text}</span>` : text;
  }

  if (!(node instanceof Element)) {
    return '';
  }

  // ! `tagName` keeps the source case for SVG and MathML elements.
  const name = node.localName.toUpperCase();

  if (name === 'BR') {
    return '<br>';
  }

  if (DROPPED_TAGS.has(name)) {
    return '';
  }

  const own = colourOf(node) ?? colour;
  const tag = SIMPLE_TAGS.get(name);
  const html = [
    ...node.childNodes,
  ].map((child) => serialize(child, own)).join('');

  return tag ? `<${tag}>${html}</${tag}>` : html;
};

export const sanitizeNote = (html: string | null): string => {
  if (!html) {
    return '';
  }

  // ! DOMParser never runs scripts or loads resources from what it parses.
  const {
    body,
  } = new DOMParser().parseFromString(html, 'text/html');

  return [
    ...body.childNodes,
  ].map((child) => serialize(child, null)).join('');
};
