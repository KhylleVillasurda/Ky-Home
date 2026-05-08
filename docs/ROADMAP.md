# Roadmap — Vault

Features are tagged P0 (must ship), P1 (ship soon after), P2 (nice to have).
Each phase should be releasable on its own — no phase depends on a future phase to be usable.

---

## Phase 0 — Skeleton (Project Setup)

The goal of Phase 0 is a compilable, runnable app with nothing in it yet.
This is the foundation everything else builds on.

- [ ] Cargo workspace initialized with `vault` binary crate
- [ ] GTK4 + libadwaita + relm4 rendering a blank window
- [ ] SQLite pool initialized, migrations directory set up
- [ ] `001_initial.sql` migration with all tables from DATA_SCHEMA.md
- [ ] `config.toml` loading from XDG config dir with defaults
- [ ] `tracing` + `tracing-subscriber` wired up (logs to stdout)
- [ ] `AppConfig` struct and TOML deserialization working
- [ ] `dirs` crate resolving XDG paths correctly
- [ ] App compiles and opens a window without crashing

**Exit criteria:** `cargo run` opens a blank libadwaita window and prints log lines.

---

## Phase 1 — Library Core (P0)

Manual game management with a visible grid UI. No importers, no art yet.

- [ ] `games` table CRUD queries (`db/queries/games.rs`)
- [ ] `Game` and `GameCandidate` structs defined
- [ ] `Platform` and `Source` enums with `sqlx::Type` derives
- [ ] Library view: scrollable grid of game cards (placeholder art)
- [ ] Game card widget: title, platform badge, placeholder cover
- [ ] Game detail panel: title, platform, source, install path, play button (stub)
- [ ] "Add Game" dialog: manual add with file picker
- [ ] Sidebar / filter bar: filter by platform and source
- [ ] Search bar: filter games by title substring
- [ ] Games persist across restarts (written to DB)

**Exit criteria:** User can manually add a game, see it in the grid, and find it with search.

---

## Phase 2 — Launch Pipeline (P0)

Games can actually be launched. This is the core product value.

- [ ] `EmulatorBackend` trait defined
- [ ] `switch.rs`, `cemu.rs`, `mgba.rs` implementing the trait
- [ ] Emulator config stored in DB and editable in settings
- [ ] `LaunchPipeline` orchestrator wired to Play button
- [ ] `ProcessManager` spawning child process and awaiting exit
- [ ] Session start/end written to `play_sessions`
- [ ] `games.play_time_secs` updated on session end
- [ ] `games.last_played_at` updated on session end
- [ ] Last played timestamp visible on game card / detail page
- [ ] Native Linux game launch via direct binary path
- [ ] Steam game launch via `steam -applaunch {appid}`

**Exit criteria:** Clicking Play on a manually added game launches the correct emulator with the ROM.

---

## Phase 3 — Performance Tools (P0)

MangoHUD, Gamescope, and GameMode support.

- [ ] `PerformanceSettings` table and queries
- [ ] Global defaults for MangoHUD / Gamescope / GameMode in `config.toml`
- [ ] Per-game performance settings panel in game detail view
- [ ] `mangohud.rs` — inject `MANGOHUD=1` and optional config path
- [ ] `gamescope.rs` — wrap launch command as `gamescope [args] -- {cmd}`
- [ ] `gamemode.rs` — prepend `gamemoderun` to launch command
- [ ] Tools gracefully skipped if binary not found on system (log warning, don't crash)

**Exit criteria:** Toggling MangoHUD on for a game launches it with the overlay visible.

---

## Phase 4 — Importers (P0)

Auto-populate the library without manual adds.

- [ ] `ImporterTrait` and coordinator defined
- [ ] Steam importer (`.acf` parser, multi-library support)
- [ ] Heroic importer (Epic + GOG JSON parsing)
- [ ] Lutris importer (read-only `pga.db` query)
- [ ] ROM scanner (recursive walk + extension map)
- [ ] Duplicate detection by `(source, source_id)` and `install_path`
- [ ] `importer_state` table updated after each scan
- [ ] "Scan Library" button in settings
- [ ] Auto-scan on first launch
- [ ] Per-importer enable/disable toggle in settings

**Exit criteria:** Steam, Heroic, and ROM folders all auto-populate after first scan.

---

## Phase 5 — Art Pipeline (P1)

Automatic cover art for every game.

- [ ] `ArtFetcher` with SteamGridDB client
- [ ] SteamGridDB API key stored in config
- [ ] Art fetch queued async after game added (importer or manual)
- [ ] Steam CDN fallback for Steam games
- [ ] Local file fallback (user-placed art respected)
- [ ] Generated placeholder for unfound games
- [ ] Art cached to disk, DB path recorded
- [ ] Game card and detail view display real art when available
- [ ] "Refresh Art" button on game detail page
- [ ] Art missing on startup → re-fetch silently in background

**Exit criteria:** After scan + art fetch, game grid shows real cover art for most games.

---

## Phase 6 — Metadata + ProtonDB (P1)

Game info and compatibility ratings.

- [ ] Steam Store API client (`metadata/steam_api.rs`)
- [ ] Fetch description, developer, publisher, genres for Steam games
- [ ] `game_metadata` table populated after art fetch
- [ ] Game detail page shows description and metadata
- [ ] ProtonDB client (`ratings/protondb.rs`)
- [ ] Fetch tier for all games with a Steam App ID
- [ ] ProtonDB badge on game card (colored by tier)
- [ ] 7-day cache refresh for ProtonDB ratings
- [ ] "Refresh Rating" button on game detail page

**Exit criteria:** Steam games show description, developer info, and ProtonDB badge.

---

## Phase 7 — Wine / Proton (P1)

Windows game support via managed Proton-GE / Wine-GE runners.

- [ ] `wine_runners` table and CRUD
- [ ] `wine_prefixes` table and CRUD
- [ ] Runner download manager (fetch GitHub releases, download + extract)
- [ ] Runner list UI in settings — shows installed versions, download new
- [ ] Per-game Wine config panel — runner selection, DXVK/Esync/Fsync toggles
- [ ] Prefix auto-created on first launch if not exists
- [ ] Proton-GE launch command construction
- [ ] Wine-GE launch command construction
- [ ] System Wine fallback
- [ ] Custom env var injection per game
- [ ] "Delete Prefix" button in game settings (with confirmation)

**Exit criteria:** A Windows game from Heroic launches correctly through Proton-GE.

---

## Phase 8 — Polish + Settings UI (P1)

Make the app feel complete and configurable.

- [ ] Settings window with sections: General, Importers, Emulators, Wine, Performance, Art, About
- [ ] Emulator path configuration UI (per emulator)
- [ ] ROM directory configuration (add/remove folders)
- [ ] API key input for SteamGridDB
- [ ] Playtime display on game cards (hours)
- [ ] Sort options: title, last played, playtime, date added
- [ ] Favorite toggle (star icon on card)
- [ ] Hide game (removes from grid, visible in hidden filter)
- [ ] Keyboard shortcuts (search focus, play selected, etc.)
- [ ] App icon + `.desktop` file for system integration

**Exit criteria:** A new user can configure and use the app entirely through the UI without editing config files.

---

## Phase 9 — P2 Features (Nice to Have)

Not required for a solid v1.0. Implement after Phase 8 is stable.

- [ ] Collections / custom categories (user-defined groups)
- [ ] Multiple art style options (SteamGridDB style selector: standard vs animated vs community picks)
- [ ] Screenshot browser (index screenshots from emulator screenshot dirs)
- [ ] Wine prefix backup and restore
- [ ] Game notes / personal review field
- [ ] Export library to JSON (for backup or migration)
- [ ] Flatpak packaging
- [ ] System tray icon + minimize to tray
- [ ] Controller navigation support for couch mode
- [ ] Additional emulators (RPCS3, PPSSPP, Dolphin, etc.)
