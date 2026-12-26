import { colourName } from '@sunkwi/steam-kit/utils/colours.utils';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';

import { t } from '$i18n/i18n';

import { NOTE_GREY, type NoteColourType } from '../notes.constants';

type NoteColourButtonPropsType = {
  active: boolean;
  colour: NoteColourType;
  onClick: () => void;
};

const NoteColourButton = ({
  active,
  colour,
  onClick,
}: NoteColourButtonPropsType) => {
  const label = `${t.notes_colour()}: ${colour === NOTE_GREY ? t.colour_grey() : colourName(colour)}`;

  return (
    <button
      aria-label={label}
      aria-pressed={active}
      className={cn(
        'size-4.5 rounded-full border hover:scale-115',
        active ? 'border-field ring-2 ring-bright' : 'border-border-strong hover:border-bright',
      )}
      data-tooltip={label}
      onClick={onClick}
      onMouseDown={(event) => event.preventDefault()}
      style={{
        backgroundColor: colour,
      }}
      type="button"
    />
  );
};

export default NoteColourButton;
