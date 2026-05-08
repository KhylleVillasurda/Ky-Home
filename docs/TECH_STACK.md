# Tech Stack — Vault

## Language
**Rust (stable)**
Chosen for low memory overhead, safety, and native binary output.
No runtime, no GC pauses — important for a launcher that stays running in the background.

---

## UI

| Crate | Version (approx) | Role |
|---|---|---|
| `gtk4` | 0.9.x | GTK4 bindings |
| `libadwaita` | 0.7.x | Adwaita widgets, theme integration |
| `relm4` | 0.9.x | Elm-style component framework on top of GTK4 |
| `relm4-components` | 0.9.x | Pre-built dialogs, file choosers |

**Why relm4 over raw gtk4-rs:**
Raw GTK4 bindings are verbose and stateful in ways that fight Rust's ownership model.
relm4 gives a message-passing component model that is much easier to reason about
and works well with async Tokio tasks posting updates back to the UI thread.

**Theme integration:**
libadwaita automatically picks up the system accent color and dark/light preference
from GNOME settings. No custom theming needed for baseline system blending.
For custom color schemes (KDE Plasma users), we expose a manual theme override in settings.

---

## Database

| Crate | Role |
|---|---|
| `sqlx` | Async SQLite driver with compile-time query checking |
| `sqlx-cli` | Migration management (dev tooling) |

**Why SQLite over alternatives:**
- `redb` / `sled` are key-value only — too weak for relational game + session data
- PostgreSQL is overkill for a local app, adds server dependency
- SQLite is a single `.db` file in `~/.local/share/vault/vault.db`
- `sqlx` macros (`query!`, `query_as!`) catch SQL errors at compile time

---

## Async

| Crate | Role |
|---|---|
| `tokio` | Full async runtime (multi-thread) |
| `tokio::process` | Non-blocking child process spawning + monitoring |

All API calls, file scanning, and process monitoring run on Tokio.
UI updates are dispatched back to the main GTK thread via relm4's sender mechanism.

---

## HTTP & APIs

| Crate | Role |
|---|---|
| `reqwest` | Async HTTP client (JSON + binary downloads) |
| `serde` | Serialization framework |
| `serde_json` | JSON parsing for all API responses |

Used for: SteamGridDB, Steam Store API, ProtonDB, Proton-GE release fetching.

---

## Configuration

| Crate | Role |
|---|---|
| `toml` | Config file format |
| `serde` + `serde_json` | Config struct de/serialization |
| `dirs` | XDG-compliant paths (`~/.config/vault/`, `~/.local/share/vault/`) |

Config file lives at `~/.config/vault/config.toml`.
App data (DB, art cache) lives at `~/.local/share/vault/`.

---

## Image Handling

| Crate | Role |
|---|---|
| `image` | Decode/re-encode cover art, resize thumbnails |
| `reqwest` | Download art blobs |

Art is downloaded once, resized to standard dimensions, saved to disk.
DB stores only the local path. GTK loads from local file URI.

---

## Wine / Proton Management

| Crate | Role |
|---|---|
| `reqwest` | Fetch Proton-GE release list from GitHub API |
| `flate2` / `tar` | Extract downloaded Proton-GE tarballs |
| `std::process` / `tokio::process` | Launch Wine/Proton with correct env |

Proton-GE releases fetched from: `https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases`

---

## Utilities

| Crate | Role |
|---|---|
| `uuid` | Generate unique IDs for games, sessions |
| `chrono` | Timestamps for sessions, last played |
| `tracing` | Structured logging |
| `tracing-subscriber` | Log output (stdout + optional file) |
| `anyhow` | Ergonomic error handling across modules |
| `thiserror` | Typed errors for public module interfaces |

---

## Dev Tooling

| Tool | Role |
|---|---|
| `sqlx-cli` | `sqlx migrate run` during dev |
| `cargo-watch` | Auto-rebuild on file change |
| `cargo-deny` | License + dep audit |
| `rust-analyzer` | IDE support |

---

## Cargo.toml (skeleton)

```toml
[package]
name = "vault"
version = "0.1.0"
edition = "2021"

[dependencies]
# UI
gtk4 = { version = "0.9", features = ["v4_12"] }
libadwaita = { version = "0.7", features = ["v1_4"] }
relm4 = { version = "0.9", features = ["macros"] }
relm4-components = "0.9"

# Async
tokio = { version = "1", features = ["full"] }

# DB
sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite", "chrono", "uuid"] }

# HTTP
reqwest = { version = "0.12", features = ["json", "stream"] }

# Serde
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Config
toml = "0.8"
dirs = "5"

# Image
image = "0.25"

# Archive extraction (Proton-GE)
flate2 = "1"
tar = "0.4"

# Utils
uuid = { version = "1", features = ["v4"] }
chrono = { version = "0.4", features = ["serde"] }
anyhow = "1"
thiserror = "1"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```
