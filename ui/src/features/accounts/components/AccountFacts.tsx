import Fact from '@sunkwi/steam-kit/components/Fact';
import AccountIdentity from '@sunkwi/steam-kit/features/steam-guard/components/AccountIdentity';
import SteamIdentifiers from '@sunkwi/steam-kit/features/steam-guard/components/SteamIdentifiers';
import type { KitAccountType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { formatDate, relativeDate } from '@sunkwi/steam-kit/utils/format.utils';

import type { AccountDto } from '$bindings/AccountDto';
import { t } from '$i18n/i18n';

import AccountPlaytimeFact from './AccountPlaytimeFact';

type AccountFactsPropsType = {
  account: AccountDto;
  person: KitAccountType;
  tracked: boolean;
};

const AccountFacts = ({
  account,
  person,
  tracked,
}: AccountFactsPropsType) => {
  const {
    last_login_seconds: lastLogin,
  } = account;

  return (
    <div className="grid grid-cols-2 gap-2">
      <Fact label={t.account_login_name()}><AccountIdentity account={person} /></Fact>
      <SteamIdentifiers account={person} />
      <Fact label={t.account_last_login()}>
        <strong>{relativeDate(lastLogin)}</strong>
        {lastLogin > 0 && (
          <>
            {' ('}
            <strong>{formatDate(lastLogin)}</strong>
            )
          </>
        )}
      </Fact>
      {tracked && <AccountPlaytimeFact account={account} />}
    </div>
  );
};

export default AccountFacts;
