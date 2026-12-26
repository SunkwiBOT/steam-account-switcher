use steam_kit::storage::Schema;
use steam_kit::{authenticator, folders};

const ACCOUNT_TABLES: &str = "
CREATE TABLE IF NOT EXISTS installation (
    root   TEXT PRIMARY KEY,
    hidden INTEGER NOT NULL DEFAULT 0,
    custom INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE IF NOT EXISTS retained_account (
    steam_id     TEXT PRIMARY KEY,
    account_name TEXT NOT NULL,
    persona_name TEXT NOT NULL,
    avatar_path  TEXT,
    timestamp    INTEGER
) STRICT;

CREATE TABLE IF NOT EXISTS rank_choice (
    steam_id     TEXT PRIMARY KEY,
    account_name TEXT NOT NULL,
    persona_name TEXT NOT NULL,
    template     TEXT NOT NULL,
    rank         TEXT NOT NULL
) STRICT;
";

const PLAYTIME_TABLES: &str = "
CREATE TABLE IF NOT EXISTS playtime_source (
    installation TEXT PRIMARY KEY,
    device       INTEGER NOT NULL,
    inode        INTEGER NOT NULL,
    modified     REAL NOT NULL,
    offset       INTEGER NOT NULL,
    head         BLOB
) STRICT;

CREATE TABLE IF NOT EXISTS playtime_meta (
    installation       TEXT PRIMARY KEY,
    tracking_started_at REAL NOT NULL,
    history_started_at  REAL NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS playtime_account (
    installation  TEXT NOT NULL,
    steam_id      TEXT NOT NULL,
    account_name  TEXT NOT NULL,
    persona_name  TEXT NOT NULL,
    total_seconds REAL NOT NULL,
    PRIMARY KEY (installation, steam_id)
) STRICT;

CREATE TABLE IF NOT EXISTS playtime_game (
    installation   TEXT NOT NULL,
    account_id     TEXT NOT NULL,
    app_id         TEXT NOT NULL,
    name           TEXT NOT NULL,
    total_seconds  REAL NOT NULL,
    sessions       INTEGER NOT NULL,
    last_played_at REAL,
    PRIMARY KEY (installation, account_id, app_id)
) STRICT;

-- Finished and running sessions share one table; `active` tells them apart and `id` keeps the order they were recorded in.
CREATE TABLE IF NOT EXISTS playtime_session (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    installation         TEXT NOT NULL,
    active               INTEGER NOT NULL,
    slot                 TEXT,
    session_id           TEXT NOT NULL,
    account_id           TEXT NOT NULL,
    account_name         TEXT NOT NULL,
    persona_name         TEXT NOT NULL,
    app_id               TEXT NOT NULL,
    game_name            TEXT NOT NULL,
    root_pid             INTEGER,
    process_create_time  REAL,
    launch_timestamp     REAL NOT NULL,
    detected_at          REAL NOT NULL,
    started_at           REAL NOT NULL,
    tracked_started_at   REAL,
    last_seen_at         REAL,
    ended_at             REAL,
    duration_seconds     REAL,
    tracking_mode        TEXT NOT NULL,
    end_reason           TEXT NOT NULL,
    exit_code            INTEGER,
    launch_command       TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS playtime_session_installation ON playtime_session (installation, active);
CREATE INDEX IF NOT EXISTS playtime_session_account ON playtime_session (installation, account_id, started_at);
";

pub const SCHEMA: Schema = Schema {
    tables: &[
        authenticator::TABLES,
        folders::TABLES,
        ACCOUNT_TABLES,
        PLAYTIME_TABLES,
    ],
    upgrades: &UPGRADES,
    secure_delete_version: 2,
};

const UPGRADES: [&str; 3] = [
    "
CREATE TABLE IF NOT EXISTS link_wal (
    steam_id  TEXT PRIMARY KEY,
    encrypted INTEGER NOT NULL,
    nonce     TEXT,
    body      TEXT NOT NULL,
    accepted  INTEGER NOT NULL
) STRICT;
",
    "
UPDATE setting SET value = '\"NEVER\"' WHERE key = 'update_interval' AND value = '\"never\"';
UPDATE setting SET value = '\"STARTUP\"' WHERE key = 'update_interval' AND value = '\"startup\"';
UPDATE setting SET value = '\"FIFTEEN_MINUTES\"' WHERE key = 'update_interval' AND value = '\"15m\"';
UPDATE setting SET value = '\"THIRTY_MINUTES\"' WHERE key = 'update_interval' AND value = '\"30m\"';
UPDATE setting SET value = '\"ONE_HOUR\"' WHERE key = 'update_interval' AND value = '\"1h\"';
UPDATE setting SET value = '\"SIX_HOURS\"' WHERE key = 'update_interval' AND value = '\"6h\"';
UPDATE setting SET value = '\"ONE_DAY\"' WHERE key = 'update_interval' AND value = '\"1d\"';
UPDATE setting SET value = '\"ONE_WEEK\"' WHERE key = 'update_interval' AND value = '\"1w\"';
UPDATE setting SET value = '\"DISPLAY_NAME\"' WHERE key = 'search_scope' AND value = '\"display_name\"';
UPDATE setting SET value = '\"IDENTIFIER\"' WHERE key = 'search_scope' AND value = '\"identifier\"';
UPDATE setting SET value = '\"BOTH\"' WHERE key = 'search_scope' AND value = '\"both\"';
UPDATE setting SET value = '\"STARTUP\"' WHERE key = 'vault_lock_interval' AND value = '\"startup\"';
UPDATE setting SET value = '\"FIVE_MINUTES\"' WHERE key = 'vault_lock_interval' AND value = '\"5m\"';
UPDATE setting SET value = '\"TEN_MINUTES\"' WHERE key = 'vault_lock_interval' AND value = '\"10m\"';
UPDATE setting SET value = '\"FIFTEEN_MINUTES\"' WHERE key = 'vault_lock_interval' AND value = '\"15m\"';
UPDATE setting SET value = '\"TWENTY_MINUTES\"' WHERE key = 'vault_lock_interval' AND value = '\"20m\"';
UPDATE setting SET value = '\"THIRTY_MINUTES\"' WHERE key = 'vault_lock_interval' AND value = '\"30m\"';
UPDATE setting SET value = '\"ONE_HOUR\"' WHERE key = 'vault_lock_interval' AND value = '\"1h\"';
UPDATE setting SET value = '\"TWO_HOURS\"' WHERE key = 'vault_lock_interval' AND value = '\"2h\"';
UPDATE setting SET value = '\"FOUR_HOURS\"' WHERE key = 'vault_lock_interval' AND value = '\"4h\"';
",
    "
CREATE TABLE IF NOT EXISTS playtime_session (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    installation         TEXT NOT NULL,
    active               INTEGER NOT NULL,
    slot                 TEXT,
    session_id           TEXT NOT NULL,
    account_id           TEXT NOT NULL,
    account_name         TEXT NOT NULL,
    persona_name         TEXT NOT NULL,
    app_id               TEXT NOT NULL,
    game_name            TEXT NOT NULL,
    root_pid             INTEGER,
    process_create_time  REAL,
    launch_timestamp     REAL NOT NULL,
    detected_at          REAL NOT NULL,
    started_at           REAL NOT NULL,
    tracked_started_at   REAL,
    last_seen_at         REAL,
    ended_at             REAL,
    duration_seconds     REAL,
    tracking_mode        TEXT NOT NULL,
    end_reason           TEXT NOT NULL,
    exit_code            INTEGER,
    launch_command       TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS playtime_session_installation ON playtime_session (installation, active);
CREATE INDEX IF NOT EXISTS playtime_session_account ON playtime_session (installation, account_id, started_at);
UPDATE playtime_session SET tracking_mode = 'PARTIAL' WHERE tracking_mode = 'partial';
UPDATE playtime_session SET tracking_mode = 'FULL' WHERE tracking_mode = 'full';
UPDATE playtime_session SET end_reason = 'REPLACED_BY_NEW_LAUNCH' WHERE end_reason = 'replaced_by_new_launch';
UPDATE playtime_session SET end_reason = 'ROOT_PROCESS_EXIT_LOG' WHERE end_reason = 'root_process_exit_log';
UPDATE playtime_session SET end_reason = 'PROCESS_MISSING_AFTER_RESTART' WHERE end_reason = 'process_missing_after_restart';
UPDATE playtime_session SET end_reason = 'PROCESS_EXIT' WHERE end_reason = 'process_exit';
UPDATE playtime_session SET end_reason = 'TRACKING_DISABLED' WHERE end_reason = 'tracking_disabled';
UPDATE playtime_session SET end_reason = 'STEAM_RUNNING_LIST' WHERE end_reason = 'steam_running_list';
",
];
