import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { createErrorTexts } from '@sunkwi/steam-kit/utils/errors.utils';
import { kitErrorMessages } from '@sunkwi/steam-kit/utils/kit-errors.utils';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';

import { UiErrorCode, type UiErrorCodeType } from '$constants/errors.constants';
import { t } from '$i18n/i18n';

const messages: Record<UiErrorCodeType, () => MessageType> = {
  ...kitErrorMessages(t),

  [UiErrorCode.ACCOUNT_NAME_REQUIRED]: () => t.error_account_name_required(),
  [UiErrorCode.STEAM_OPERATION_BUSY]: () => t.error_steam_operation_busy(),
  [UiErrorCode.NO_STEAM_INSTALLATION]: () => rich(t.error_no_steam_installation, {
    settings: t.settings_title(),
  }),
  [UiErrorCode.STEAM_FOLDER_REQUIRED]: () => t.error_steam_folder_required(),
  [UiErrorCode.PROTECTED_FOLDER]: () => t.error_protected_folder(),
  [UiErrorCode.SAVED_ACCOUNT_FOLDER]: () => rich(t.error_saved_account_folder, {
    folder: t.guard_saved_folder(),
  }),
  [UiErrorCode.NOTE_TOO_LONG]: () => t.error_note_too_long(),
  [UiErrorCode.INVALID_NOTE]: () => t.error_invalid_note(),
  [UiErrorCode.ACCOUNT_LOCAL]: () => t.error_account_local(),
  [UiErrorCode.ACCOUNT_UNAVAILABLE]: () => t.error_account_unavailable(),
  [UiErrorCode.PLAYTIME_UNAVAILABLE]: () => t.error_playtime_unavailable(),
  [UiErrorCode.PLAYTIME_BUSY]: () => t.error_playtime_busy(),
  [UiErrorCode.INVALID_STEAM_FILE]: () => t.error_invalid_steam_file(),
  [UiErrorCode.STEAM_START_FAILED]: () => t.error_steam_start_failed(),
  [UiErrorCode.STEAM_KEEPS_CLOSING]: () => t.error_steam_keeps_closing(),
  [UiErrorCode.STEAM_STILL_CLOSING]: () => t.error_steam_still_closing(),
  [UiErrorCode.STEAM_STOP_FAILED]: () => t.error_steam_stop_failed(),
  [UiErrorCode.UNSAFE_DATA_REMOVAL]: () => t.error_unsafe_data_removal(),
  [UiErrorCode.STEAM_REGISTRY_FAILED]: () => t.error_steam_registry_failed(),
  [UiErrorCode.FOLDER_NOT_FOUND]: () => t.error_folder_not_found(),
  [UiErrorCode.NOT_STEAM_FOLDER]: () => t.error_not_steam_folder(),
};

export const {
  errorMessage,
  resolveErrorCode,
} = createErrorTexts(messages, UiErrorCode.UNKNOWN_ERROR);
