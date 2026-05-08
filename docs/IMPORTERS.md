# Importers — Vault

Importers scan external sources and populate the `games` table.
They are run on first launch, on manual trigger from settings, and optionally on a timer.
Importers are additive — they never delete games from the library, only add new ones.
Duplicate detection is done by matching `source` + `source_id`.

---

## ImporterTrait

```rust
// importers/mod.rs

#[async_trait::async_trait]
pub trait Importer {
    fn source(&self) -> Source;

    /// Scan source and return discovered games (not yet in DB)
    async fn scan(&self) -> anyhow::Result<Vec<GameCandidate>>;
}

/// A game discovered by an importer, before DB insertion
pub struct GameCandidate {
    pub title: String,
    pub platform: Platform,
    pub source: Source,
    pub source_id: Option<String>,   // e.g. Steam App ID
    pub install_path: Option<String>,
}
```

After scanning, the coordinator (`run_all_importers()`) inserts new `GameCandidate`s
into `games` and queues art + metadata fetch for each.

---

## 1. Steam Importer

**Source:** `Steam`
**Scan path:** `~/.local/share/Steam/steamapps/`

### How it works

1. List all `.acf` (App Cache Files) in the `steamapps/` directory
2. Parse each `.acf` — they are a Valve KeyValues text format (like JSON but not)
3. Extract `appid`, `name`, `installdir`
4. Construct `install_path` as `steamapps/common/{installdir}/`
5. Detect any additional Steam library paths from `steamapps/libraryfolders.vdf`
   and scan those too

### ACF parsing

ACF files look like:
```
"AppState"
{
    "appid"     "1234567"
    "name"      "Some Game"
    "installdir" "SomeGame"
    ...
}
```

No external crate needed — simple line-by-line key/value parsing.
Key and value are quoted strings on the same line, tab-separated.

### Result

```
platform:   NativeLinux (assumed — could be Windows if no Linux build detected)
source:     Steam
source_id:  "{appid}"
install_path: ~/.local/share/Steam/steamapps/common/{installdir}/
```

**Note:** Steam games launch via `steam -applaunch {appid}`, not via direct binary.
`install_path` is stored for display purposes but the launch command always uses the App ID.

---

## 2. Heroic Importer

**Source:** `Heroic`
**Scan path:** `~/.config/heroic/`

Heroic manages Epic Games and GOG games (and optionally Amazon). It stores game metadata
as JSON files.

### Epic Games

File: `~/.config/heroic/legendaryConfig/legendary/installed.json`

This is a JSON object keyed by app name:
```json
{
  "SomeAppName": {
    "app_name": "SomeAppName",
    "title": "Some Game Title",
    "install_path": "/home/user/Games/Heroic/SomeGame",
    "platform": "Windows",
    ...
  }
}
```

Parse with `serde_json`. Extract `app_name`, `title`, `install_path`, `platform`.

### GOG Games

File: `~/.config/heroic/gog_store/installed.json`

Similar structure — JSON array or object of installed GOG games.
Extract `app_name` (GOG product ID), `title`, `install_path`, `platform`.

### Result

```
platform:   NativeLinux | Windows (from "platform" field)
source:     Heroic
source_id:  "{app_name}"
install_path: from JSON
```

Games with `platform = Windows` will need a Wine prefix created on first launch.
Vault should detect this and prompt the user to configure a runner if none is set.

---

## 3. Lutris Importer

**Source:** `Lutris`
**Scan path:** `~/.local/share/lutris/`

Lutris stores installed games in a SQLite database.

### Lutris DB

File: `~/.local/share/lutris/pga.db`

Table: `games`
Key columns: `id`, `name`, `slug`, `runner`, `directory`, `installed`

```sql
SELECT id, name, slug, runner, directory
FROM games
WHERE installed = 1;
```

Open with a read-only `rusqlite` connection (do NOT use the sqlx pool — this is an external DB).

### Mapping Lutris runners to Vault platforms

| Lutris runner | Vault platform |
|---|---|
| `wine` | Windows |
| `steam` | NativeLinux (skip — Steam importer covers these) |
| `linux` | NativeLinux |
| `libretro` | (use core name to guess platform — skip for now) |

### Result

```
platform:   Derived from runner
source:     Lutris
source_id:  "{slug}"
install_path: directory field
```

---

## 4. ROM Scanner

**Source:** `ROM`
**Scan path:** User-configured in settings (one or more root directories)

### How it works

1. Recursively walk each configured ROM directory
2. For each file, check extension against the extension → platform map (see EMULATOR_SPEC.md)
3. If extension is recognized, create a `GameCandidate`
4. Title is derived from filename: strip extension, replace underscores/dots with spaces,
   apply title case

### Title cleaning examples

```
"super_mario_world.gba" → "Super Mario World"
"The.Legend.of.Zelda.xci" → "The Legend Of Zelda"
"Metroid Fusion (USA).gba" → "Metroid Fusion (USA)"   ← preserve region tag
```

Keep region tags (text in parentheses) in the title — useful for disambiguation.

### Deduplication

If the same ROM file is found across two scan runs, match on `install_path` (exact file path).
Do not insert duplicates.

### Result

```
platform:   Derived from file extension
source:     ROM
source_id:  NULL (no external ID — matched by install_path)
install_path: Absolute path to ROM file
```

---

## 5. Manual Add

Not a scanner — triggered by the user via "Add Game" dialog in the UI.

User provides:
- Title (required)
- Platform (required, dropdown)
- File/binary path (required, file picker)
- Source (defaults to `Manual`)
- Cover art (optional, file picker — skips art fetch if provided)

On submit, directly insert into `games` and queue art fetch if no art was provided.

---

## Coordinator

```rust
// importers/mod.rs

pub async fn run_all_importers(pool: &sqlx::SqlitePool, config: &AppConfig) {
    let importers: Vec<Box<dyn Importer>> = vec![
        Box::new(SteamImporter::new()),
        Box::new(HeroicImporter::new()),
        Box::new(LutrisImporter::new()),
        Box::new(RomScanner::new(&config.rom_directories)),
    ];

    for importer in importers {
        match importer.scan().await {
            Ok(candidates) => {
                for candidate in candidates {
                    insert_if_new(pool, candidate).await;
                }
                update_importer_state(pool, importer.source()).await;
            }
            Err(e) => {
                tracing::warn!("Importer {:?} failed: {}", importer.source(), e);
                // Non-fatal — continue with other importers
            }
        }
    }
}

async fn insert_if_new(pool: &sqlx::SqlitePool, candidate: GameCandidate) {
    // Check if (source, source_id) or (source, install_path) already exists
    // If not, insert and queue art + metadata fetch
}
```

---

## Scan Scheduling

| Trigger | Behavior |
|---|---|
| App first launch | Run all importers automatically |
| App subsequent launches | Run only if last scan > 24 hours ago (configurable) |
| Manual "Scan Library" button | Run all importers immediately regardless of timing |
| Settings: disable auto-scan | Never run automatically, only on manual trigger |
