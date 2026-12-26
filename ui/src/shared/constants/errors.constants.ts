import { FormErrorCode } from '@sunkwi/steam-kit/constants/form-errors.constants';

import { ErrorCode } from '$bindings/ErrorCode';

export const UiErrorCode = {
  ...ErrorCode,
  ACCOUNT_NAME_REQUIRED: FormErrorCode.ACCOUNT_NAME_REQUIRED,
  GUARD_CODE_REQUIRED: FormErrorCode.GUARD_CODE_REQUIRED,
  PASSWORD_MISMATCH: FormErrorCode.PASSWORD_MISMATCH,
  REVOCATION_CODE_REQUIRED: FormErrorCode.REVOCATION_CODE_REQUIRED,
  STEAM_PASSWORD_REQUIRED: FormErrorCode.STEAM_PASSWORD_REQUIRED,
} as const;

export type UiErrorCodeType = keyof typeof UiErrorCode;
