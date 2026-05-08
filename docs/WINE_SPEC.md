# Wine / Proton Spec — Vault

Vault manages Wine and Proton runners in a Heroic-style model:
- Each Windows game gets its own isolated Wine prefix
- Runners (Proton-GE, Wine-GE) are downloaded and managed by Vault
- Per-game configuration for DXVK, Esync, Fsync, and env vars

---

## Concepts

| Term | Meaning |
|---|---|
| **Runner** | A Wine or Proton build that Vault downloads and manages (e.g. Proton-GE-9-20) |
| **Prefix** | A `WINEPREFIX` directory — the fake Windows filesystem for a specific game |
| **System Wine** | Wine installed by the user's package manager — not managed by Vault |

---

## Runner Types

### Proton-GE (Recommended default for most games)
- Community Proton build with extra patches, codecs, and fixes not in upstream Proton
- GitHub releases: `https://github.com/GloriousEggroll/proton-ge-custom/releases`
- Format: `.tar.gz` tarball, extracted to `~/.local/share/vault/runners/Proton-GE-{version}/`
- Invoked via its `proton` script:
  ```
  STEAM_COMPAT_DATA_PATH={prefix_parent} \
  STEAM_COMPAT_CLIENT_INSTALL_PATH={runner_path} \
  {runner_path}/proton run {game_binary}
  ```

### Wine-GE (For non-Steam games that need Wine, not Proton)
- Community Wine build tuned for gaming, fewer Steam-specific assumptions
- GitHub releases: `https://github.com/GloriousEggroll/wine-ge-custom/releases`
- Format: `.tar.xz` tarball, extracted to `~/.local/share/vault/runners/Wine-GE-{version}/`
- Invoked via its `bin/wine` or `bin/wine64` binary:
  ```
  WINEPREFIX={prefix_path} \
  {runner_path}/bin/wine {game_binary}
  ```

### System Wine
- User's system-installed Wine — Vault does not manage version or location
- Binary auto-detected from `$PATH` (`which wine`)
- Useful for users who prefer managing Wine themselves
- Same prefix model applies

---

## Prefix Model

Each game that runs under Wine gets its own prefix directory.

**Default prefix location:**
```
~/.local/share/vault/prefixes/{game_id}/
```

Inside the prefix dir, Wine creates its own directory structure (`drive_c/`, `system.reg`, etc.).
Vault does not touch the prefix internals — only creates the directory and passes `WINEPREFIX` to the runner.

**Prefix lifecycle:**
1. **Create** — On first launch, Vault runs wine/proton with the empty prefix dir to initialize it
2. **Use** — Every subsequent launch reuses the same prefix
3. **Delete** — User can delete a prefix from the game settings (removes the folder on disk)
4. **Reset** — Delete then re-create on next launch

---

## Per-Game Wine Configuration

Stored in `wine_prefixes` table. Configurable per game from the game detail page.

| Setting | Default | Notes |
|---|---|---|
| Runner type | ProtonGE | Which runner to use |
| Runner version | Latest installed | Which specific version |
| DXVK | Enabled | Vulkan-based D3D9/10/11 translation |
| Esync | Enabled | eventfd-based sync, reduces CPU overhead |
| Fsync | Enabled | futex-based sync, better than Esync if kernel supports it |
| Env overrides | None | Additional env vars (e.g. `DXVK_HUD=1`) |

---

## Launch Command Construction (Wine path)

For a game with `source = Manual` and `runner_type = ProtonGE`:

```rust
// wine/mod.rs

pub fn build_wine_command(
    game: &Game,
    prefix: &WinePrefix,
    runner: &WineRunner,
    perf: &PerformanceSettings,
) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(&runner.proton_script_path);

    cmd.arg("run")
       .arg(game.install_path.as_ref().unwrap());

    // Required Proton env vars
    cmd.env("STEAM_COMPAT_DATA_PATH", &prefix.prefix_path);
    cmd.env("STEAM_COMPAT_CLIENT_INSTALL_PATH", &runner.install_path);

    // Wine tuning
    if prefix.esync_enabled { cmd.env("WINEESYNC", "1"); }
    if prefix.fsync_enabled { cmd.env("WINEFSYNC", "1"); }
    if prefix.dxvk_enabled  { cmd.env("DXVK_ENABLE", "1"); }

    // Game-specific env overrides
    for (k, v) in &prefix.env_overrides {
        cmd.env(k, v);
    }

    cmd
}
```

For `runner_type = WineGE`:

```rust
let mut cmd = tokio::process::Command::new(format!("{}/bin/wine", runner.install_path));
cmd.arg(game.install_path.as_ref().unwrap());
cmd.env("WINEPREFIX", &prefix.prefix_path);
// + esync/fsync/dxvk + overrides same as above
```

---

## Runner Manager

Vault provides a built-in runner download manager, similar to Heroic's.

**Fetch available releases:**
```
GET https://api.github.com/repos/GloriousEggroll/proton-ge-custom/releases
GET https://api.github.com/repos/GloriousEggroll/wine-ge-custom/releases
```

**Install flow:**
1. Fetch release list (show in settings UI)
2. User selects version to install
3. Download `.tar.gz` / `.tar.xz` asset with progress bar
4. Extract to `~/.local/share/vault/runners/{name}/`
5. Insert row into `wine_runners` table
6. Available immediately for game assignment

**Uninstall flow:**
1. Check no active game prefix references this runner
2. Delete directory from disk
3. Remove row from `wine_runners`
4. Games that referenced it fall back to system Wine (logged as warning)

---

## DXVK

Vault does not manage DXVK separately. Proton-GE and Wine-GE both ship with DXVK bundled.
The `dxvk_enabled` flag in `wine_prefixes` controls whether Vault sets `DXVK_ENABLE=1`
in the environment. Actual DXVK installation is handled by the runner itself on first prefix init.

---

## Heroic Parity Checklist

These are the Heroic behaviors Vault should match:

- [x] Per-game isolated prefix
- [x] Proton-GE download and version management
- [x] Wine-GE download and version management
- [x] Per-game runner selection (override default)
- [x] DXVK / Esync / Fsync toggles per game
- [x] Custom env var injection per game
- [ ] GOG galaxy integration (out of scope — handled by Heroic importer)
- [ ] Epic Online Services (out of scope)
- [ ] Wine prefix backup/restore (P2 feature — nice to have)
