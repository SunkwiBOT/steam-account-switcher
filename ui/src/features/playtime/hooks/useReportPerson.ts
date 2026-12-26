import type { AvatarSourceType } from '@sunkwi/steam-kit/types/people.types';

import { useSnapshot } from '$api/snapshot.queries';
import { isNameHidden } from '$features/accounts/account-visibility.utils';
import { t } from '$i18n/i18n';

type PersonType = {
  avatar: string | null;
  initial: string;
  persona_name: string;
};

const useReportPerson = (): ((person: PersonType) => AvatarSourceType) => {
  const masked = useSnapshot((snapshot) => snapshot.masked) === true;

  return (person) => ({
    avatar: person.avatar,
    hidden: isNameHidden(person, masked) ? t.common_hidden_value : undefined,
    initial: person.initial,
  });
};

export default useReportPerson;
