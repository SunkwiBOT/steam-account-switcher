import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { inline, strong } from '@sunkwi/steam-kit/utils/messages.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';

import { useSnapshot } from '$api/snapshot.queries';
import { useTrackingEnabled } from '$features/playtime/playtime.queries';
import { formatPlaytime } from '$features/playtime/playtime.utils';

const ActiveGames = () => {
  const tracked = useTrackingEnabled();
  const games = useSnapshot((snapshot) => snapshot.active_games) ?? [];

  if (!tracked || games.length === 0) {
    return null;
  }

  const played = games.flatMap(({
    elapsed_seconds: seconds,
    name,
  }, index) => [
    ...inline(index > 0 ? ', ' : ''),
    ...strong(name),
    ...inline(' ('),
    ...strong(formatPlaytime(seconds)),
    ...inline(')'),
  ]);

  return (
    <span className="max-w-75 truncate px-1 text-note font-semibold text-primary" ref={tooltip(played)}>
      <MessageText content={played} />
    </span>
  );
};

export default ActiveGames;
