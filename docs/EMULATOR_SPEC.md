# Emulator Spec — Vault

Vault uses a trait-based emulator abstraction. Each emulator module implements
`EmulatorBackend` and is responsible for building the correct launch command
from a game's `install_path` and the stored `EmulatorConfig`.

---

## EmulatorBackend Trait

```rust
// emulators/mod.rs

pub trait EmulatorBackend {
    /// Unique identifier string matching the emulator_configs.id in DB
    fn platform(&self) -> Platform;

    /// Build the full launch command for a given ROM/game path
    fn build_command(
        &self,
        config: &EmulatorConfig,
        rom_path: &str,
    ) -> anyhow::Result<tokio::process::Command>;

    /// Validate that the configured binary exists and is executable
    fn validate(&self, config: &EmulatorConfig) -> anyhow::Result<()>;
}
```

---

## Launch Template Syntax

`launch_template` in `emulator_configs` is a string with placeholders:

| Placeholder | Replaced with |
|---|---|
| `{binary}` | Absolute path to emulator binary |
| `{rom}` | Absolute path to ROM/game file |
| `{flags}` | Expanded `extra_flags` array joined by spaces |

**Examples:**
```
{binary} {rom} {flags}
{binary} -f {rom} {flags}
{binary} --no-gui {rom}
```

The template is parsed at launch time. Any unknown placeholder is left as-is and logged as a warning.

---

## Supported Emulators

### 1. Switch — Citron / Ryujinx Community Fork

**Platform:** `Switch`
**Supported file types:** `.nsp`, `.xci`, `.nca`
**Binary name:** `citron` or `ryujinx` (user-configured path)

**Default launch template:**
```
{binary} {rom} {flags}
```

**Common extra flags:**
```json
["--fullscreen"]
```

**Notes:**
- Citron and Ryujinx forks share the same CLI interface — same template works for both.
- User provides their own binary path. Vault does not download or manage the emulator binary itself.
- Games should be in `.nsp` or `.xci` format (user provides legally-dumped copies).
- Per-game shader cache lives inside the emulator's own data dir — Vault does not manage this.
- Firmware and keys (`prod.keys`, `title.keys`) are managed by the emulator, not Vault.

**Config example stored in DB:**
```
name:             "Citron (Switch)"
platform:         Switch
binary_path:      /home/user/.local/bin/citron
launch_template:  {binary} {rom} {flags}
extra_flags:      []
is_default:       true
```

---

### 2. Cemu — Wii U Emulator

**Platform:** `WiiU`
**Supported file types:** `.wud`, `.wux`, `.rpx`, `.wua`
**Binary name:** `Cemu` (AppImage or extracted binary)

**Default launch template:**
```
{binary} -g {rom} {flags}
```

**Common extra flags:**
```json
["-f"]
```
(`-f` = fullscreen at launch)

**Notes:**
- Cemu on Linux is a native port. No Wine needed.
- The `-g` flag specifies the game path. This is required and must come before `{flags}`.
- For `.rpx` games (extracted dumps), `{rom}` points to the `.rpx` file inside the game folder.
- For `.wua` (compressed all-in-one), point directly to the `.wua` file.
- Cemu stores its own shader caches and save data in its configured mlc path — Vault does not touch this.

**Config example:**
```
name:             "Cemu (Wii U)"
platform:         WiiU
binary_path:      /home/user/Cemu/Cemu
launch_template:  {binary} -g {rom} {flags}
extra_flags:      ["-f"]
is_default:       true
```

---

### 3. mGBA — Game Boy Advance / GBC / GB

**Platform:** `GBA` (also handles `GBC`, `GB` — platform detection by extension)
**Supported file types:** `.gba`, `.gbc`, `.gb`
**Binary name:** `mgba` or `mgba-qt`

**Default launch template:**
```
{binary} {flags} {rom}
```

**Common extra flags:**
```json
["-f"]
```
(`-f` = fullscreen)

**Notes:**
- mGBA takes the ROM path as the final argument (no flag prefix needed).
- mGBA supports `.gba`, `.gbc`, and `.gb` — Vault detects platform by file extension at scan time.
- Save states and battery saves are stored by mGBA in its configured saves directory.
- `-s {n}` flag loads a save state slot at launch (could be a future per-game config option).

**Config example:**
```
name:             "mGBA"
platform:         GBA
binary_path:      /usr/bin/mgba
launch_template:  {binary} {flags} {rom}
extra_flags:      ["-f"]
is_default:       true
```

---

## Adding a New Emulator (Future)

To add a new emulator:

1. Add new variant to `Platform` enum in `library/types.rs`
2. Create `emulators/{name}.rs` implementing `EmulatorBackend`
3. Register in `emulators/mod.rs` match arm
4. Add ROM file extensions to `importers/rom_scanner.rs` extension map
5. Insert a default `emulator_configs` row in the initial migration or settings UI

No changes needed to the launch pipeline, process manager, or performance tools.

---

## ROM File Extension → Platform Map

Used by the ROM scanner importer to auto-detect platform from file extension.

```rust
pub fn extension_to_platform(ext: &str) -> Option<Platform> {
    match ext.to_lowercase().as_str() {
        "nsp" | "xci" | "nca"      => Some(Platform::Switch),
        "wud" | "wux" | "rpx" | "wua" => Some(Platform::WiiU),
        "gba"                       => Some(Platform::Gba),
        "gbc"                       => Some(Platform::Gbc),
        "gb"                        => Some(Platform::Gb),
        _                           => None,
    }
}
```
