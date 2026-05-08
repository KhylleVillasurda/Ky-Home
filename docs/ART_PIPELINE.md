# Art Pipeline — Vault

Vault automatically fetches and caches cover art, hero banners, and logos for every game.
Art is fetched once and stored locally. The pipeline runs after a game is added to the library,
either via importer or manual add.

---

## Art Types

| Type | Dimensions | Format | Used for |
|---|---|---|---|
| `cover` | 600×900 (2:3) | JPEG | Game grid cards |
| `hero` | 1920×620 | JPEG | Detail page banner |
| `logo` | Variable | PNG (transparent) | Overlaid on hero image |
| `icon` | 256×256 | PNG | Taskbar / small list view |

All art is resized and re-encoded locally after download to enforce consistent dimensions
and reduce disk usage. Original aspect ratio is preserved with letterboxing if needed.

---

## Source Priority Chain

Art is attempted in this order. First successful result wins and is cached.
If all sources fail, the game card shows a generated placeholder (title text on colored background).

```
1. SteamGridDB API        ← Primary source for all game types
2. Steam CDN              ← Fallback for games with a Steam App ID
3. Local file             ← User manually dropped art into the art directory
4. Generated placeholder  ← Always succeeds, used as last resort
```

**ProtonDB** is NOT in the art pipeline. It is fetched separately for ratings only.
See `ratings/protondb.rs`.

---

## SteamGridDB

**API docs:** https://www.steamgriddb.com/api/v2
**Requires:** Free API key (stored in `config.toml`)
**Rate limit:** 1 request/second recommended

### Search Flow

1. **Find game ID** — Search SteamGridDB by game title:
   ```
   GET /api/v2/search/autocomplete/{title}
   ```
   If the game has a Steam App ID, use the direct lookup instead:
   ```
   GET /api/v2/games/steam/{steam_app_id}
   ```

2. **Fetch art by type:**
   ```
   GET /api/v2/grids/game/{sgdb_id}?dimensions=600x900   ← cover
   GET /api/v2/heroes/game/{sgdb_id}                      ← hero
   GET /api/v2/logos/game/{sgdb_id}                       ← logo
   GET /api/v2/icons/game/{sgdb_id}                       ← icon
   ```

3. **Select image** — Take the first result with `humor: false` and highest `score`.

4. **Download and cache** — Save to `~/.local/share/vault/art/{game_id}/{type}.jpg`

### SteamGridDB Response Struct

```rust
#[derive(serde::Deserialize)]
pub struct SgdbSearchResult {
    pub id: u64,
    pub name: String,
}

#[derive(serde::Deserialize)]
pub struct SgdbImageResult {
    pub id: u64,
    pub score: i64,
    pub url: String,
    pub humor: bool,
    pub nsfw: bool,
    pub width: u32,
    pub height: u32,
}

#[derive(serde::Deserialize)]
pub struct SgdbResponse<T> {
    pub success: bool,
    pub data: Vec<T>,
}
```

---

## Steam CDN Fallback

Only applies to games where `source = Steam` or `steam_app_id` is known.

| Art type | URL pattern |
|---|---|
| Cover (portrait) | `https://cdn.akamai.steamstatic.com/steam/apps/{app_id}/library_600x900.jpg` |
| Hero | `https://cdn.akamai.steamstatic.com/steam/apps/{app_id}/library_hero.jpg` |
| Logo | `https://cdn.akamai.steamstatic.com/steam/apps/{app_id}/logo.png` |
| Icon | `https://cdn.akamai.steamstatic.com/steam/apps/{app_id}/capsule_231x87.jpg` |

These URLs are stable and do not require authentication.
Download directly and run through the same resize/encode pipeline.

---

## Local File Fallback

If the user manually places art files at:
```
~/.local/share/vault/art/{game_id}/cover.jpg
~/.local/share/vault/art/{game_id}/hero.jpg
```

Vault detects them before fetching from APIs. Local files are never overwritten by auto-fetch.
This is the intended path for emulated games that can't be found on SteamGridDB.

---

## Generated Placeholder

If no art source succeeds, generate a placeholder at runtime (not saved to disk):
- Background color derived from a hash of the game title (consistent per title)
- Game title text centered, white, truncated if needed
- Same dimensions as the `cover` type

This is rendered in GTK directly without saving a file.

---

## Caching Strategy

- Art is fetched **once** per game per type and never re-fetched unless:
  - User manually triggers "Refresh Art" from the game detail page
  - The local file is missing (deleted externally)
- `art_cache` table records `fetched_at` timestamp and `source_url`
- On startup, Vault checks for missing local files referenced in `art_cache` and re-fetches them
- Art fetch runs **async in the background** after a game is added — the UI shows a placeholder
  and swaps in the real art when the download completes

---

## Art Fetch Module Interface

```rust
// art/mod.rs

pub struct ArtFetcher {
    steamgriddb: SteamGridDbClient,
    http: reqwest::Client,
    cache_dir: std::path::PathBuf,
}

impl ArtFetcher {
    /// Fetch all art types for a game. Saves to disk and updates art_cache table.
    pub async fn fetch_all(
        &self,
        game: &Game,
        pool: &sqlx::SqlitePool,
    ) -> anyhow::Result<()>;

    /// Fetch a single art type. Returns local path on success.
    pub async fn fetch_one(
        &self,
        game: &Game,
        art_type: ArtType,
        pool: &sqlx::SqlitePool,
    ) -> anyhow::Result<String>;

    /// Check if art already exists on disk for this game + type.
    pub fn is_cached(&self, game_id: &str, art_type: ArtType) -> bool;
}

pub enum ArtType {
    Cover,
    Hero,
    Logo,
    Icon,
}
```

---

## ProtonDB Integration (Ratings, Not Art)

ProtonDB is queried separately from the art pipeline. It provides a compatibility
tier for Windows games run through Proton.

**API endpoint:**
```
GET https://www.protondb.com/api/v1/reports/summaries/{steam_app_id}.json
```

**Response fields used:**
```rust
#[derive(serde::Deserialize)]
pub struct ProtonDbSummary {
    pub tier: String,        // "platinum" | "gold" | "silver" | "bronze" | "borked" | "pending"
    pub total: u32,          // Total number of reports
    pub trendingTier: String,
}
```

**When it runs:**
- After a game is added that has a `steam_app_id` and `source = Steam` or `source = Heroic`
- On manual "Refresh Rating" from game detail
- Cached in `games.protondb_tier` — refreshed if `protondb_fetched_at` is older than 7 days

**Display:**
- Shown as a colored badge on the game card and detail page
- Tier colors: Platinum (#b0c4de), Gold (#ffd700), Silver (#c0c0c0), Bronze (#cd7f32), Borked (#e74c3c)
- Not shown for native Linux games or emulated games (not applicable)
