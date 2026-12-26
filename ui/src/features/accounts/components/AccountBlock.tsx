import PanelTitle, { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

type AccountBlockPropsType = {
  children: ReactNode;
  framed: boolean;
  icon: LucideIcon;
  iconSize: PanelIcon;
  title: string;
};

const AccountBlock = ({
  children,
  framed,
  icon,
  iconSize,
  title,
}: AccountBlockPropsType) => (
  <section className={cn('flex min-w-0 flex-col gap-1.5', framed && 'rounded-lg border bg-field p-3')} data-slot="account-block">
    <PanelTitle icon={icon} iconSize={iconSize}>{title}</PanelTitle>
    {children}
  </section>
);

export default AccountBlock;
