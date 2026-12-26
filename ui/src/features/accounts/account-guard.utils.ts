import type { AccountDto } from '$bindings/AccountDto';
import type { VaultStatusDto } from '$bindings/VaultStatusDto';
import { t } from '$i18n/i18n';

export const guardActionLabel = ({
  has_authenticator: authenticated,
  pending,
}: Pick<AccountDto, 'has_authenticator' | 'pending'>, {
  indexed,
  locked,
}: Pick<VaultStatusDto, 'indexed' | 'locked'>): string => {
  // ! A locked vault without an index does not say which accounts it holds.
  if (authenticated || (locked && !indexed)) {
    return t.guard_open_action();
  }

  return pending ? t.guard_pending_resume_action() : t.guard_setup();
};
