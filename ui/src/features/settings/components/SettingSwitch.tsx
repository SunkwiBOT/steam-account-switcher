import SettingToggle from '@sunkwi/steam-kit/components/SettingToggle';

import type { AppSettingsType } from '../settings.types';
import {
  editSetting,
  useSetting,
  useSettingsState,
} from '../settings-draft.store';

type SwitchedType = {
  [Key in keyof AppSettingsType]: AppSettingsType[Key] extends boolean ? Key : never;
}[keyof AppSettingsType];

type SettingSwitchPropsType = {
  disabled?: boolean;
  forced?: boolean;
  inverted: boolean;
  label: string;
  name: SwitchedType;
};

const SettingSwitch = ({
  disabled,
  forced,
  inverted,
  label,
  name,
}: SettingSwitchPropsType) => {
  const chosen = useSetting(name);
  const value = forced ?? chosen;
  const {
    saving,
  } = useSettingsState();

  return (
    <SettingToggle
      checked={value !== undefined && value !== inverted}
      disabled={disabled === true || forced !== undefined || value === undefined || saving}
      label={label}
      onChange={(enabled) => {
        editSetting(name, enabled !== inverted);
      }}
    />
  );
};

export default SettingSwitch;
