# Architecture — Vault (working title)

## Overview

Vault is a native Linux game launcher built with GTK4 + libadwaita and a Rust backend.
It unifies native Linux games, Wine/Proton games, and emulated games (Switch, Wii U, GBA)
into a single library with automatic cover art, ProtonDB ratings, playtime tracking,
and per-game performance tooling (MangoHUD, Gamescope, GameMode).

---

## High-Level Data Flow

```
[Library Importers] ──► [Game DB (SQLite)] ──► [UI Layer (relm4)]
                                │                       │
                    [Metadata + Art Pipeline]    [Launch Pipeline]
                                │                       │
                    [SteamGridDB / Steam API]   [Process Manager]
                    [ProtonDB Ratings]           [Emulator Backend]
                                                [Wine Prefix Manager]
                                                [Performance Wrappers]
```

---

## Module Map

```
vault/
├── src/
│   ├── main.rs                    # App entry, GTK init, relm4 bootstrap
│   │
│   ├── config/
│   │   ├── mod.rs                 # Load/save app config (TOML)
│   │   └── schema.rs              # AppConfig struct (paths, API keys, defaults)
│   │
│   ├── db/
│   │   ├── mod.rs                 # SQLite pool init via sqlx
│   │   ├── migrations/            # .sql migration files (run at startup)
│   │   └── queries/               # One file per domain (games.rs, sessions.rs, etc.)
│   │
│   ├── library/
│   │   ├── mod.rs                 # GameLibrary — CRUD, search, filter
│   │   └── types.rs               # Game, Platform, Source enums + structs
│   │
│   ├── importers/
│   │   ├── mod.rs                 # ImporterTrait, run_all_importers()
│   │   ├── steam.rs               # Parse ~/.local/share/Steam/steamapps/
│   │   ├── heroic.rs              # Parse ~/.config/heroic/ (GOG + Epic games)
│   │   ├── lutris.rs              # Parse ~/.local/share/lutris/
│   │   └── rom_scanner.rs         # Recursive ROM folder scan, extension → platform map
│   │
│   ├── emulators/
│   │   ├── mod.rs                 # EmulatorBackend trait
│   │   ├── switch.rs              # Switch emulator (Citron/Ryujinx fork) config + launch
│   │   ├── cemu.rs                # Cemu (Wii U) config + launch
│   │   └── mgba.rs                # mGBA (GBA/GBC/GB) config + launch
│   │
│   ├── wine/
│   │   ├── mod.rs                 # Wine subsystem coordinator
│   │   ├── prefix_manager.rs      # Create/delete/repair per-game Wine prefixes
│   │   └── runner_manager.rs      # Download and manage Proton-GE / Wine-GE builds
│   │
│   ├── metadata/
│   │   ├── mod.rs                 # MetadataProvider trait + fetch coordinator
│   │   └── steam_api.rs           # Steam Store API — description, developer, release date
│   │
│   ├── art/
│   │   ├── mod.rs                 # ArtFetcher — try sources in priority order
│   │   ├── steamgriddb.rs         # SteamGridDB API client (cover, hero, logo, icon)
│   │   ├── steam_store.rs         # Steam CDN art fallback for Steam games
│   │   └── cache.rs               # Save art to disk, track in DB, serve local paths
│   │
│   ├── ratings/
│   │   └── protondb.rs            # ProtonDB API — fetch tier (Platinum/Gold/etc.) per AppID
│   │
│   ├── performance/
│   │   ├── mod.rs                 # PerformanceProfile struct, build env + args
│   │   ├── mangohud.rs            # Inject MANGOHUD=1, optional config path
│   │   ├── gamescope.rs           # Wrap launch command in gamescope with configured args
│   │   └── gamemode.rs            # Prepend gamemoderun to launch command
│   │
│   ├── launcher/
│   │   ├── mod.rs                 # LaunchPipeline — orchestrate all pre/post launch steps
│   │   └── process_manager.rs     # Spawn process, track PID, capture exit code, emit events
│   │
│   └── ui/
│       ├── mod.rs                 # Root app component (relm4 AppModel)
│       ├── library_view.rs        # Grid/list of game cards
│       ├── game_card.rs           # Individual game card widget
│       ├── game_detail.rs         # Side panel / detail page for selected game
│       ├── settings.rs            # App settings window
│       ├── emulator_settings.rs   # Per-emulator path + flag configuration
│       └── add_game_dialog.rs     # Manual game add form
│
├── migrations/
│   ├── 001_initial.sql
│   ├── 002_performance_settings.sql
│   └── ...
│
├── docs/                          # You are here
├── Cargo.toml
└── config.toml.example            # Shipped default config template
```

---

## Launch Pipeline (per game)

When a user clicks **Play**, the following happens in order:

1. **Pre-launch hooks**
   - Check if GameMode should be activated (`gamemode` daemon ping)
   - Build Gamescope wrapper args if enabled for this game
   - Build MangoHUD env vars if enabled for this game

2. **Resolve launch command**
   - If `source = Steam` → `steam -applaunch {app_id}`
   - If `source = Native` → direct binary path
   - If `source = Wine/Proton` → resolve runner binary + prefix, build Wine env
   - If `source = Emulated` → resolve emulator binary + ROM path via EmulatorBackend trait

3. **Wrap with performance tools** (if enabled)
   - Gamescope wraps the whole command: `gamescope [args] -- {command}`
   - MangoHUD injects via env: `MANGOHUD=1 MANGOHUD_CONFIG=... {command}`
   - GameMode prepends: `gamemoderun {command}`

4. **Spawn process**
   - `tokio::process::Command` spawns the child
   - PID is recorded, session start time written to DB

5. **Monitor**
   - Process exit is awaited asynchronously
   - On exit: session end time written, duration calculated, UI notified

6. **Post-launch**
   - Play session saved to `play_sessions` table
   - Playtime aggregated on `games.play_time_seconds`

---

## Key Design Decisions

| Decision | Choice | Reason |
|---|---|---|
| UI Framework | relm4 (GTK4 + libadwaita) | Native system theme + accent color support |
| Database | SQLite via sqlx | Local, relational, compile-time queries, no server |
| Async runtime | Tokio | Non-blocking IO for API calls + process monitoring |
| Config format | TOML | Human-readable, serde-compatible |
| HTTP client | reqwest | Async, easy JSON, well maintained |
| Emulator abstraction | Trait-based | Easy to add new emulators without touching launch logic |
| Art storage | Local disk cache + DB path ref | Avoids re-fetching, survives API downtime |
| Wine management | Heroic-style per-game prefix | Clean isolation, matches user expectations |
