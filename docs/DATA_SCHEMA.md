# Data Schema — Vault

All data lives in a single SQLite file at `~/.local/share/vault/vault.db`.
Migrations are numbered SQL files applied at startup via sqlx.

---

## Table: `games`

The central table. One row per game regardless of source or platform.

```sql
CREATE TABLE games (
    id              TEXT PRIMARY KEY,          -- UUID v4
    title           TEXT NOT NULL,
    platform        TEXT NOT NULL,             -- See Platform enum below
    source          TEXT NOT NULL,             -- See Source enum below
    source_id       TEXT,                      -- e.g. Steam App ID, Heroic game ID
    install_path    TEXT,                      -- Absolute path to binary or ROM file
    cover_path      TEXT,                      -- Local path to cached cover art
    hero_path       TEXT,                      -- Local path to cached hero/banner art
    logo_path       TEXT,                      -- Local path to cached logo art
    is_favorite     INTEGER NOT NULL DEFAULT 0,
    is_hidden       INTEGER NOT NULL DEFAULT 0,
    play_time_secs  INTEGER NOT NULL DEFAULT 0, -- Aggregate of all sessions
    last_played_at  TEXT,                      -- ISO8601 timestamp
    added_at        TEXT NOT NULL,             -- ISO8601 timestamp
    protondb_tier   TEXT,                      -- Platinum, Gold, Silver, Bronze, Borked, Native
    protondb_fetched_at TEXT                   -- When the rating was last checked
);
```

**Platform enum (stored as TEXT):**
`Switch | WiiU | GBA | GBC | GB | NES | SNES | PS1 | PS2 | NativeLinux | Windows`

**Source enum (stored as TEXT):**
`Steam | Heroic | Lutris | ROM | Manual`

---

## Table: `game_metadata`

Extended info fetched from Steam Store API or IGDB. Kept separate so it can be
re-fetched independently without touching the core game row.

```sql
CREATE TABLE game_metadata (
    id              TEXT PRIMARY KEY,          -- UUID v4
    game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    description     TEXT,
    short_desc      TEXT,
    developer       TEXT,
    publisher       TEXT,
    release_date    TEXT,                      -- ISO8601 date string
    genres          TEXT,                      -- JSON array: ["Action", "RPG"]
    tags            TEXT,                      -- JSON array: ["Singleplayer", "Moddable"]
    steam_app_id    TEXT,                      -- Null if not on Steam
    fetched_at      TEXT NOT NULL              -- ISO8601 timestamp
);
```

---

## Table: `play_sessions`

One row per play session. Never deleted — used to reconstruct full history.

```sql
CREATE TABLE play_sessions (
    id              TEXT PRIMARY KEY,          -- UUID v4
    game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    started_at      TEXT NOT NULL,             -- ISO8601 timestamp
    ended_at        TEXT,                      -- NULL if session is currently active
    duration_secs   INTEGER                    -- Computed on session end
);
```

---

## Table: `emulator_configs`

One row per emulator installation. Multiple rows for same emulator allowed
(e.g. two Switch emulator builds). Games reference these by ID.

```sql
CREATE TABLE emulator_configs (
    id              TEXT PRIMARY KEY,          -- UUID v4
    name            TEXT NOT NULL,             -- Display name e.g. "Citron (Switch)"
    platform        TEXT NOT NULL,             -- Matches Platform enum
    binary_path     TEXT NOT NULL,             -- Absolute path to emulator executable
    launch_template TEXT NOT NULL,             -- See EMULATOR_SPEC.md for template syntax
    extra_flags     TEXT,                      -- JSON array of additional CLI flags
    core_path       TEXT,                      -- For RetroArch-style cores (future use)
    is_default      INTEGER NOT NULL DEFAULT 0 -- One default per platform
);
```

---

## Table: `game_emulator_overrides`

Lets a specific game use a non-default emulator (e.g. a game that needs an older build).

```sql
CREATE TABLE game_emulator_overrides (
    game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    emulator_id     TEXT NOT NULL REFERENCES emulator_configs(id) ON DELETE CASCADE,
    PRIMARY KEY (game_id)
);
```

---

## Table: `wine_prefixes`

One row per game that runs under Wine/Proton. Managed like Heroic's per-game prefix model.

```sql
CREATE TABLE wine_prefixes (
    id              TEXT PRIMARY KEY,          -- UUID v4
    game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    prefix_path     TEXT NOT NULL,             -- Absolute path to WINEPREFIX dir
    runner_type     TEXT NOT NULL,             -- "ProtonGE" | "WineGE" | "SystemWine"
    runner_id       TEXT REFERENCES wine_runners(id),
    env_overrides   TEXT,                      -- JSON object: extra env vars for this game
    dxvk_enabled    INTEGER NOT NULL DEFAULT 1,
    esync_enabled   INTEGER NOT NULL DEFAULT 1,
    fsync_enabled   INTEGER NOT NULL DEFAULT 1
);
```

---

## Table: `wine_runners`

Downloaded Proton-GE / Wine-GE builds managed by Vault.

```sql
CREATE TABLE wine_runners (
    id              TEXT PRIMARY KEY,          -- UUID v4
    name            TEXT NOT NULL,             -- e.g. "Proton-GE-9-20"
    runner_type     TEXT NOT NULL,             -- "ProtonGE" | "WineGE"
    version         TEXT NOT NULL,             -- e.g. "9-20"
    install_path    TEXT NOT NULL,             -- Absolute path to extracted runner
    installed_at    TEXT NOT NULL              -- ISO8601 timestamp
);
```

---

## Table: `performance_settings`

Per-game performance tool configuration. Falls back to app-wide defaults if not set.

```sql
CREATE TABLE performance_settings (
    id                  TEXT PRIMARY KEY,      -- UUID v4
    game_id             TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    mangohud_enabled    INTEGER NOT NULL DEFAULT 0,
    mangohud_config     TEXT,                  -- Path to custom MangoHUD config file
    gamescope_enabled   INTEGER NOT NULL DEFAULT 0,
    gamescope_args      TEXT,                  -- Raw gamescope argument string
    gamemode_enabled    INTEGER NOT NULL DEFAULT 0,
    env_vars            TEXT                   -- JSON: extra env vars for this game
);
```

---

## Table: `art_cache`

Tracks all downloaded art assets. Prevents re-fetching and records source for attribution.

```sql
CREATE TABLE art_cache (
    id              TEXT PRIMARY KEY,          -- UUID v4
    game_id         TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
    art_type        TEXT NOT NULL,             -- "cover" | "hero" | "logo" | "icon"
    local_path      TEXT NOT NULL,             -- Absolute path on disk
    source          TEXT NOT NULL,             -- "SteamGridDB" | "Steam" | "Local"
    source_url      TEXT,                      -- Original URL (for debugging/re-fetch)
    fetched_at      TEXT NOT NULL              -- ISO8601 timestamp
);
```

---

## Table: `importer_state`

Tracks when each importer last ran and how many games it found.
Used to show "last scanned" in settings and avoid redundant full re-scans.

```sql
CREATE TABLE importer_state (
    source          TEXT PRIMARY KEY,          -- "Steam" | "Heroic" | "Lutris" | "ROM"
    last_scanned_at TEXT NOT NULL,
    games_found     INTEGER NOT NULL DEFAULT 0,
    scan_path       TEXT                       -- The path that was scanned
);
```

---

## Rust Structs (mirrors schema)

```rust
// library/types.rs

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub platform: Platform,
    pub source: Source,
    pub source_id: Option<String>,
    pub install_path: Option<String>,
    pub cover_path: Option<String>,
    pub hero_path: Option<String>,
    pub logo_path: Option<String>,
    pub is_favorite: bool,
    pub is_hidden: bool,
    pub play_time_secs: i64,
    pub last_played_at: Option<chrono::DateTime<chrono::Utc>>,
    pub added_at: chrono::DateTime<chrono::Utc>,
    pub protondb_tier: Option<String>,
    pub protondb_fetched_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Platform {
    Switch,
    WiiU,
    Gba,
    Gbc,
    Gb,
    NativeLinux,
    Windows,
    // Extend as needed
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Source {
    Steam,
    Heroic,
    Lutris,
    Rom,
    Manual,
}

#[derive(Debug, Clone)]
pub struct PlaySession {
    pub id: String,
    pub game_id: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_secs: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct EmulatorConfig {
    pub id: String,
    pub name: String,
    pub platform: Platform,
    pub binary_path: String,
    pub launch_template: String,
    pub extra_flags: Vec<String>,
    pub core_path: Option<String>,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct WinePrefix {
    pub id: String,
    pub game_id: String,
    pub prefix_path: String,
    pub runner_type: RunnerType,
    pub runner_id: Option<String>,
    pub env_overrides: std::collections::HashMap<String, String>,
    pub dxvk_enabled: bool,
    pub esync_enabled: bool,
    pub fsync_enabled: bool,
}

#[derive(Debug, Clone)]
pub enum RunnerType {
    ProtonGe,
    WineGe,
    SystemWine,
}

#[derive(Debug, Clone)]
pub struct PerformanceSettings {
    pub id: String,
    pub game_id: String,
    pub mangohud_enabled: bool,
    pub mangohud_config: Option<String>,
    pub gamescope_enabled: bool,
    pub gamescope_args: Option<String>,
    pub gamemode_enabled: bool,
    pub env_vars: std::collections::HashMap<String, String>,
}
```

---

## Art Directory Layout

```
~/.local/share/vault/
├── vault.db
├── art/
│   ├── {game_id}/
│   │   ├── cover.jpg       # 600×900 (2:3 portrait)
│   │   ├── hero.jpg        # 1920×620 (banner)
│   │   ├── logo.png        # Transparent PNG
│   │   └── icon.png        # 256×256
│   └── ...
└── runners/
    ├── Proton-GE-9-20/
    └── Wine-GE-8-25/
```
