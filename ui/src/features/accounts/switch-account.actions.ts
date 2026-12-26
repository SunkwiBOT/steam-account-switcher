import { ToastKind } from '@sunkwi/steam-kit/constants/toasts.constants';
import { askConfirm } from '@sunkwi/steam-kit/stores/confirm.store';
import type { KitAccountType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { accountById as kitAccountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { toast } from '@sunkwi/steam-kit/utils/toasts.utils';
import {
  ArrowRightLeft,
  Play,
  TriangleAlert,
} from 'lucide-react';

import { request } from '$api/commands';
import {
  accountById,
  applySnapshot,
  currentSnapshot,
} from '$api/snapshot.queries';
import { SwitchOutcomeKind } from '$bindings/SwitchOutcomeKind';
import { selectedRoot } from '$features/installations/installations.utils';
import { t } from '$i18n/i18n';
import {
  isBusy,
  whileBusy,
  whileSwitching,
} from '$layout/busy.store';
import { quietly } from '$utils/quietly.utils';

import { isAsking, syncSnapshot } from './accounts.actions';
import { closeAccountDetails } from './accounts.store';

type OutcomeType = {
  description: (inputs: {
    account: string;
  }) => string;
  kind: ToastKind;
  title: () => string;
};

const OUTCOMES: Readonly<Record<SwitchOutcomeKind, OutcomeType>> = {
  [SwitchOutcomeKind.ALREADY_ACTIVE]: {
    description: (inputs) => t.account_switch_already_active(inputs),
    kind: ToastKind.INFO,
    title: () => t.toast_already_active_title(),
  },
  [SwitchOutcomeKind.STARTED]: {
    description: (inputs) => t.account_start_success(inputs),
    kind: ToastKind.SUCCESS,
    title: () => t.toast_account_started_title(),
  },
  [SwitchOutcomeKind.SWITCHED]: {
    description: (inputs) => t.account_switch_success(inputs),
    kind: ToastKind.SUCCESS,
    title: () => t.toast_account_switched_title(),
  },
};

const announce = (account: KitAccountType, outcome: SwitchOutcomeKind): void => {
  const {
    description,
    kind,
    title,
  } = OUTCOMES[outcome];

  toast(kind, title(), {
    account,
    description: rich(description, {
      account: account.display_name,
    }),
  });
};

const announceQuestion = (account: KitAccountType, outcome: SwitchOutcomeKind): void => toast(
  ToastKind.INFO,
  OUTCOMES[outcome].title(),
  {
    account,
    description: rich(t.account_switch_steam_asks, {
      account: account.display_name,
      section: t.steam_client_interface(),
      setting: t.steam_client_ask_account(),
      settings: t.steam_client_settings(),
    }),
  },
);

const performSwitch = (account: KitAccountType): Promise<void> => whileSwitching(account.steam_id, async () => {
  const {
    outcome,
    snapshot,
    steam_asks_which_account: asksWhichAccount,
  } = await request('switch_account', {
    steamId: account.steam_id,
  });

  applySnapshot(snapshot);

  // ! An account already in use leaves Steam open: it asks nothing.
  if (asksWhichAccount && outcome !== SwitchOutcomeKind.ALREADY_ACTIVE) {
    announceQuestion(account, outcome);
  } else {
    announce(account, outcome);
  }
});

const currentRoot = (): string | undefined => {
  const snapshot = currentSnapshot();

  return snapshot && selectedRoot(snapshot);
};

type SwitchType = {
  account: KitAccountType;
  busyLabel: () => string;
  isInterrupted: () => boolean;
};

const askToStopGames = (games: readonly string[], {
  account,
  busyLabel,
  isInterrupted,
}: SwitchType): void => askConfirm({
  account,
  action: async () => {
    if (!isInterrupted()) {
      await performSwitch(account);
    }

    return true;
  },
  busyLabel,
  confirmLabel: t.account_switch_games_action,
  danger: true,
  icon: TriangleAlert,
  text: () => rich(t.account_switch_games_warning, {
    account: account.display_name,
    games: games.join(', '),
  }),
  title: () => t.account_switch_games_title({
    count: games.length,
  }),
});

const askToSwitch = (account: KitAccountType, running: boolean): void => {
  const root = currentRoot();

  const change: SwitchType = {
    account,
    busyLabel: running ? t.account_switch_pending : t.account_start_pending,
    isInterrupted: () => isBusy() || currentRoot() !== root,
  };

  askConfirm({
    account,
    action: async () => {
      if (change.isInterrupted()) {
        return true;
      }

      const games = await whileBusy(t.account_switch_games_pending(), () => request('running_steam_games'));

      if (change.isInterrupted()) {
        return true;
      }

      if (games.length > 0) {
        askToStopGames(games, change);
      } else {
        await performSwitch(account);
      }

      return true;
    },
    busyLabel: change.busyLabel,
    confirmLabel: running ? t.account_switch_action : t.account_start_action,
    danger: false,
    icon: running ? ArrowRightLeft : Play,
    text: () => rich(running ? t.account_switch_confirm : t.account_start_confirm, {
      account: account.display_name,
    }),
    title: running ? t.account_switch_title : t.account_start_action,
  });
};

const isSteamRunning = (): boolean => currentSnapshot()?.steam_running === true;

export const switchAccount = async (steamId: string): Promise<void> => {
  // ! Steam is often still closing when the window gets the focus back, and its last snapshot.
  if (accountById(steamId)?.is_current && isSteamRunning()) {
    await quietly(() => syncSnapshot('snapshot'));
  }

  const account = kitAccountById(steamId);
  const known = accountById(steamId);

  if (isAsking() || !account || !known) {
    return;
  }

  if (!known.is_local) {
    toast(ToastKind.ERROR, t.toast_sign_in_required_title(), {
      account,
      description: t.account_switch_sign_in_required(),
    });

    return;
  }

  closeAccountDetails();

  const running = isSteamRunning();

  if (known.is_current && running) {
    announce(account, SwitchOutcomeKind.ALREADY_ACTIVE);
  } else {
    askToSwitch(account, running);
  }
};
