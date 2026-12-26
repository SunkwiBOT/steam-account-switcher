import CopyButton from '@sunkwi/steam-kit/components/CopyButton';
import FieldLabel from '@sunkwi/steam-kit/primitives/field-label';
import Input from '@sunkwi/steam-kit/primitives/input';
import { Copy } from 'lucide-react';
import { useId } from 'react';

import { t } from '$i18n/i18n';

type DatabasePathPropsType = {
  path: string;
};

const DatabasePath = ({
  path,
}: DatabasePathPropsType) => {
  const id = useId();

  return (
    <div className="mt-3.5 min-w-0">
      <FieldLabel asChild={true}><label htmlFor={id}>{t.playtime_data_file()}</label></FieldLabel>
      <div className="flex items-center gap-1.5">
        <Input className="w-auto flex-1" data-tooltip={path} id={id} readOnly={true} value={path} />
        <CopyButton
          copyKey={`playtime-path:${path}`}
          icon={Copy}
          label={t.playtime_path_copy()}
          read={() => path}
          valueLabel={t.playtime_path_label()}
        />
      </div>
    </div>
  );
};

export default DatabasePath;
