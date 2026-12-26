import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import type { ComponentProps } from 'react';

type CardIconPropsType = Omit<ComponentProps<'span'>, 'aria-hidden'>;

const CardIcon = ({
  className,
  ...props
}: CardIconPropsType) => (
  <span
    {...props}
    aria-hidden="true"
    className={cn('flex size-15.5 shrink-0 items-center justify-center rounded-full bg-secondary', className)}
  />
);

export default CardIcon;
