import type { KitEventsType } from '@sunkwi/steam-kit/api/kit-events.utils';
import type { Language } from '@sunkwi/steam-kit/constants/language.constants';

import type { AppInfoDto } from '$bindings/AppInfoDto';
import type { BackupImportDto } from '$bindings/BackupImportDto';
import type { CodeInfo } from '$bindings/CodeInfo';
import type { ConfirmationItem } from '$bindings/ConfirmationItem';
import type { CreatedFolderDto } from '$bindings/CreatedFolderDto';
import type { GuardKind } from '$bindings/GuardKind';
import type { LinkStart } from '$bindings/LinkStart';
import type { LoginBegin } from '$bindings/LoginBegin';
import type { LoginResult } from '$bindings/LoginResult';
import type { LogSnapshot } from '$bindings/LogSnapshot';
import type { PlaytimeSnapshotDto } from '$bindings/PlaytimeSnapshotDto';
import type { ReportDto } from '$bindings/ReportDto';
import type { SearchScope } from '$bindings/SearchScope';
import type { SnapshotDto } from '$bindings/SnapshotDto';
import type { SwitchResultDto } from '$bindings/SwitchResultDto';
import type { UpdateInfoDto } from '$bindings/UpdateInfoDto';
import type { UpdateInterval } from '$bindings/UpdateInterval';
import type { VaultLockInterval } from '$bindings/VaultLockInterval';

export type AppCommandsType = {
  account_login_name: {
    args: {
      steamId: string;
    };
    result: string;
  };
  account_report: {
    args: {
      steamId: string;
    };
    result: ReportDto;
  };
  add_custom_installation: {
    args: {
      path: string;
    };
    result: SnapshotDto;
  };
  add_steam_account: {
    args: undefined;
    result: SnapshotDto;
  };
  answer_steam_closing: {
    args: {
      force: boolean;
    };
    result: null;
  };
  app_info: {
    args: undefined;
    result: AppInfoDto;
  };
  apply_update: {
    args: {
      version: string;
    };
    result: null;
  };
  assign_folder: {
    args: {
      folderId: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  authenticator_lock: {
    args: undefined;
    result: SnapshotDto;
  };
  authenticator_set_passphrase: {
    args: {
      currentPassword?: string | null;
      passphrase: string | null;
    };
    result: SnapshotDto;
  };
  authenticator_start_over: {
    args: {
      passphrase: string;
    };
    result: SnapshotDto;
  };
  authenticator_unlock: {
    args: {
      passphrase: string;
    };
    result: SnapshotDto;
  };
  autostart_status: {
    args: undefined;
    result: boolean;
  };
  check_for_update: {
    args: undefined;
    result: UpdateInfoDto | null;
  };
  clear_playtime_data: {
    args: undefined;
    result: SnapshotDto;
  };
  clipboard_write_text: {
    args: {
      text: string;
    };
    result: null;
  };
  create_folder: {
    args: {
      color?: string | null;
      icon?: string | null;
      name: string;
    };
    result: CreatedFolderDto;
  };
  delete_folder: {
    args: {
      id: string;
    };
    result: SnapshotDto;
  };
  download_update: {
    args: undefined;
    result: string;
  };
  forget_saved_account: {
    args: {
      steamId: string;
    };
    result: SnapshotDto;
  };
  frontend_ready: {
    args: undefined;
    result: null;
  };
  logs_open_directory: {
    args: undefined;
    result: null;
  };
  logs_snapshot: {
    args: {
      previous: boolean;
    };
    result: LogSnapshot;
  };
  machine_report: {
    args: undefined;
    result: ReportDto;
  };
  open_repository: {
    args: undefined;
    result: null;
  };
  open_web_link: {
    args: {
      url: string;
    };
    result: null;
  };
  playtime_snapshot: {
    args: undefined;
    result: PlaytimeSnapshotDto;
  };
  refresh: {
    args: undefined;
    result: SnapshotDto;
  };
  remove_account: {
    args: {
      cleanupUserdata: boolean;
      steamId: string;
    };
    result: SnapshotDto;
  };
  remove_custom_installation: {
    args: {
      root: string;
    };
    result: SnapshotDto;
  };
  running_steam_games: {
    args: undefined;
    result: string[];
  };
  select_installation: {
    args: {
      index: number;
    };
    result: SnapshotDto;
  };
  set_account_color: {
    args: {
      color: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  set_account_note: {
    args: {
      note: string;
      steamId: string;
    };
    result: SnapshotDto;
  };
  set_autostart: {
    args: {
      enabled: boolean;
    };
    result: boolean;
  };
  set_close_to_tray: {
    args: {
      closeToTray: boolean;
    };
    result: SnapshotDto;
  };
  set_folder_color: {
    args: {
      color: string | null;
      id: string;
    };
    result: SnapshotDto;
  };
  set_folder_icon: {
    args: {
      icon: string | null;
      id: string;
    };
    result: SnapshotDto;
  };
  set_installation_hidden: {
    args: {
      hidden: boolean;
      root: string;
    };
    result: SnapshotDto;
  };
  set_installation_selector_shown: {
    args: {
      shown: boolean;
    };
    result: SnapshotDto;
  };
  set_language: {
    args: {
      language: Language;
    };
    result: SnapshotDto;
  };
  set_masked: {
    args: {
      masked: boolean;
    };
    result: SnapshotDto;
  };
  set_rank: {
    args: {
      rank: string;
      steamId: string;
      template: string;
    };
    result: SnapshotDto;
  };
  set_search_scope: {
    args: {
      scope: SearchScope;
    };
    result: SnapshotDto;
  };
  set_steam_ids_visible: {
    args: {
      visible: boolean;
    };
    result: SnapshotDto;
  };
  set_tracking_enabled: {
    args: {
      enabled: boolean;
    };
    result: SnapshotDto;
  };
  set_update_interval: {
    args: {
      interval: UpdateInterval;
    };
    result: SnapshotDto;
  };
  set_vault_lock_interval: {
    args: {
      interval: VaultLockInterval;
    };
    result: SnapshotDto;
  };
  set_vault_offer_dismissed: {
    args: undefined;
    result: SnapshotDto;
  };
  set_window_active: {
    args: {
      active: boolean;
    };
    result: null;
  };
  snapshot: {
    args: undefined;
    result: SnapshotDto;
  };
  steam_guard_code: {
    args: {
      steamId: string;
    };
    result: CodeInfo;
  };
  steam_guard_confirmation_action: {
    args: {
      accept: boolean;
      id: string;
      nonce: string;
      steamId: string;
    };
    result: null;
  };
  steam_guard_confirmations: {
    args: {
      steamId: string;
    };
    result: ConfirmationItem[];
  };
  steam_guard_export_backup: {
    args: {
      password: string | null;
      steamId: string | null;
    };
    result: number | null;
  };
  steam_guard_import: {
    args: {
      passkey?: string | null;
      steamId?: string | null;
    };
    result: SnapshotDto | null;
  };
  steam_guard_import_backup: {
    args: {
      password: string | null;
    };
    result: BackupImportDto | null;
  };
  steam_guard_link_cancel: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_link_finalize: {
    args: {
      confirmCode: string;
      sessionId: string;
    };
    result: SnapshotDto;
  };
  steam_guard_link_revoke: {
    args: {
      revocationCode: string;
      sessionId: string;
    };
    result: null;
  };
  steam_guard_link_start: {
    args: {
      steamId: string;
    };
    result: LinkStart;
  };
  steam_guard_link_transfer_finish: {
    args: {
      sessionId: string;
      smsCode: string;
    };
    result: SnapshotDto;
  };
  steam_guard_link_transfer_start: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_login_cancel: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_login_finish: {
    args: {
      code?: string | null;
      guardKind?: GuardKind | null;
      sessionId: string;
      steamId: string;
    };
    result: LoginResult;
  };
  steam_guard_login_password: {
    args: {
      accountName: string;
      password: string;
    } | {
      password: string;
      steamId: string;
    };
    result: LoginBegin;
  };
  steam_guard_remove: {
    args: {
      revocationCode?: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  steam_guard_revocation_code: {
    args: {
      steamId: string;
    };
    result: string;
  };
  switch_account: {
    args: {
      steamId: string;
    };
    result: SwitchResultDto;
  };
  tray_shown: {
    args: undefined;
    result: boolean;
  };
  update_folder: {
    args: {
      color: string | null;
      icon: string | null;
      id: string;
      name: string;
    };
    result: SnapshotDto;
  };
};

export type AppEventsType = KitEventsType & {
  // ! `true` when what is recorded changed: an open report is no longer right.
  'playtime-tick': boolean;
  'snapshot-outdated': undefined;
  // ! `true` once Steam takes long to close, `false` when that wait is over.
  'steam-closing': boolean;
  // ! It closed a second time right after its start.
  'steam-keeps-closing': undefined;
  'steam-running': boolean;
  'switch-requested': string;
};
