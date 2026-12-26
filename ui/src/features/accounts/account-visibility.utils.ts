import type { AccountDto } from '$bindings/AccountDto';

// ! The backend masks a name it knows no public profile for.
export const isNameHidden = (account: Pick<AccountDto, 'persona_name'>, masked: boolean): boolean => (
  masked && !account.persona_name
);
