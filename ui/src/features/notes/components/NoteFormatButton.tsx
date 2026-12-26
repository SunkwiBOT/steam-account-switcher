import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import type { LucideIcon } from 'lucide-react';

type NoteFormatButtonPropsType = {
  active?: boolean;
  icon: LucideIcon;
  label: string;
  onClick: () => void;
};

const NoteFormatButton = ({
  active,
  icon: Icon,
  label,
  onClick,
}: NoteFormatButtonPropsType) => (
  <button
    aria-label={label}
    aria-pressed={active}
    className={cn(
      'inline-flex size-7 items-center justify-center rounded-md border bg-field text-foreground hover:border-primary hover:text-bright',
      active === true && 'border-primary bg-secondary text-bright',
    )}
    data-tooltip={label}
    onClick={onClick}
    // ! The text keeps the focus and its selection.
    onMouseDown={(event) => event.preventDefault()}
    type="button"
  >
    <Icon size={15} />
  </button>
);

export default NoteFormatButton;
