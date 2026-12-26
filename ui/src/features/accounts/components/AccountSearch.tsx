import SearchInput from '@sunkwi/steam-kit/components/SearchInput';

import { t } from '$i18n/i18n';

import { searchAccounts, useAccountsStore } from '../accounts.store';

const AccountSearch = () => {
  const search = useAccountsStore((store) => store.search);

  return <SearchInput onChange={searchAccounts} placeholder={t.accounts_search_placeholder()} value={search} />;
};

export default AccountSearch;
