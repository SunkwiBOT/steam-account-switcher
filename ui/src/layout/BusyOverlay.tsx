import { useDialogsStore } from '@sunkwi/steam-kit/stores/dialogs.store';

import Spinner from '$components/common/Spinner';
import { DialogId } from '$constants/dialogs.constants';
import { t } from '$i18n/i18n';

import { useBusyStore } from './busy.store';

const BusyOverlay = () => {
  const {
    switchingId,
    text,
  } = useBusyStore();
  // ! That dialog says itself what the application waits for, and has buttons to press.
  const explained = useDialogsStore(({
    dialogs,
  }) => dialogs.some(({
    id,
  }) => id === DialogId.STEAM_CLOSING));

  if (explained || (switchingId === null && text === null)) {
    return null;
  }

  return (
    <div
      aria-live="polite"
      className="fixed inset-0 z-90 flex flex-col items-center justify-center gap-3.5 bg-busy text-strong"
      role="status"
      tabIndex={-1}
    >
      <Spinner />
      <p>{text ?? t.account_switch_pending()}</p>
    </div>
  );
};

export default BusyOverlay;
