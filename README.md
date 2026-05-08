# Vault

Vault is a native Linux game launcher built with **GTK4**, **libadwaita**, and a **Rust** backend. It unifies native Linux games, Wine/Proton games, and emulated games (Switch, Wii U, GBA) into a single library with a clean, modern interface.

## Features

- **Unified Library**: Support for native Linux games, Steam, Heroic, Lutris, and ROMs.
- **Automatic Metadata**: Fetch cover art, descriptions, and ratings automatically.
- **Performance Tooling**: Per-game configuration for MangoHUD, Gamescope, and GameMode.
- **Wine/Proton Management**: Integrated Wine prefix management and runner downloads.
- **Playtime Tracking**: Monitor your gaming sessions across all platforms.
- **Modern UI**: Built with libadwaita for a consistent GNOME-style experience.

## Tech Stack

- **Backend**: [Rust](https://www.rust-lang.org/)
- **UI Framework**: [GTK4](https://www.gtk.org/) + [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/) via [relm4](https://relm4.org/)
- **Database**: [SQLite](https://sqlite.org/) with [sqlx](https://github.com/launchbadge/sqlx)
- **Async Runtime**: [Tokio](https://tokio.rs/)
- **Metadata Sources**: SteamGridDB, Steam Store API, ProtonDB

## Getting Started

### Prerequisites

- Rust toolchain (stable)
- GTK4 and libadwaita development libraries
- SQLite 3

### Configuration

Copy the example configuration file and customize it for your system:

```bash
cp config.toml.example config.toml
```

### Running

```bash
cargo run
```

## Documentation

For more detailed information, check the `docs/` directory:
- [Architecture](docs/ARCHITECTURE.md)
- [Tech Stack](docs/TECH_STACK.md)
- [Roadmap](docs/ROADMAP.md)
- [Data Schema](docs/DATA_SCHEMA.md)

## License

[License details go here]
