# Release notes

## 2.0.5 — rebuilt for Horizon Nightly 2026-12-30

Rebuilt for Horizon Nightly 2026-12-30 (`66610a2`, Minecraft 26.4.1). No behaviour, setting or translation change since 2.0.4.

## 2.0.4 — rebuilt for Horizon Nightly 2026-12-28

Rebuilt for Horizon Nightly 2026-12-28 (`0ee5716`, Minecraft 26.4.1). No behaviour, setting or translation change since 2.0.3.

## 2.0.3 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`32847fd`, Minecraft 26.4.1). No behaviour, setting or translation change since 2.0.2.

## 2.0.2 - 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`050b304`, Minecraft 26.4.1). No behaviour, setting or translation change since 2.0.1.

## 2.0.0 - 2026-12-22

This registry release gathers the 1.1.6, 1.1.7 and 1.1.8 fixes:

- **Modified food values.** The tooltip and both hands read the stack's `minecraft:food` component, including values changed by mods and data packs. On Horizon Nightly `c666da0`, where an inventory stack can arrive without that component, the mod asks the integrated server for the food values of the held stack and the hovered menu slot (survival inventory, container screens, and the creative screen's inventory and hotbar slots).
- **Negative values.** A food with negative nutrition or saturation shows its sign in tooltips (`-2 / -1`) and a red saturation row. A negative hunger draws empty drumstick outlines with a negative note past ten icons (`x-11`); the held-food preview draws no golden icons for a loss.
- **Creative inventory.** Tooltips in the creative screen now show the stack's own values, as in the survival inventory.

### Package

- `appleskin_plus.hmod`, 3897008 bytes
- sha256 `d8466bfc34e19cc6a5bda6b873ed988e08e94499cf43e2493e44266f52a54565`
- Horizon build `c666da0ce8ba97d5542e9d321d40f9df10455e29` (Nightly 2026-12-20), mod API 0.2
- `cargo test` (62 tests) and `cargo horizon-mod check dist/appleskin_plus.hmod` pass

### Upgrade from 1.1.5

Replace the file in Horizon's mods folder (`%APPDATA%\horizon\horizon-mods\` on Windows) or install it from the launcher's **Mods** page. Settings and worlds are untouched.

## 1.1.8 - 2026-12-21

Negative food values were still wrong in 1.1.7. This release fixes them:

- **Negative hunger keeps its drumstick row.** A food that removes hunger shows one empty drumstick outline per two points, as AppleSkin's negative outline does, with a negative note past ten icons (`x-11`). 1.1.7 had dropped the row, so the loss was invisible with the numbers option off.
- **A small loss stays a loss in the numbers.** A negative saturation that rounds to zero now prints `-0`, not `+0`. `-0.0` still prints `+0`.
- **The held-food saturation gain keeps its sign.** A negative nutrition that lowers the cap below the current saturation is a negative gain, not zero. The HUD still draws no golden preview for a loss.
- **Negative saturation and exhaustion from the server are kept.** The F3 line shows them instead of clamping them to zero; the overlays draw nothing below zero, as the original does.
- **Extremes stay bounded.** Negative hunger and saturation at `i32::MIN` and `-f32::MAX` keep their sign, their note and their single icon.

### Package

- `appleskin_plus.hmod`, 3897009 bytes
- sha256 `4523c01a3df65184c3c0d0af224f6741510b37dbac61c3072456533db276ca34`
- Horizon build `c666da0ce8ba97d5542e9d321d40f9df10455e29` (Nightly 2026-12-20), mod API 0.2
- `cargo test` (62 tests) and `cargo horizon-mod check` pass

### Upgrade from 1.1.7

Replace the file in Horizon's mods folder (`%APPDATA%\horizon\horizon-mods\` on Windows) or install it from the launcher's **Mods** page. Settings and worlds are untouched.

## 1.1.1 - 2026-12-12

Three languages were missing. This release adds them:

- **English (United Kingdom)** (`en_gb`): British English, with its own spelling ("whilst", "overlaid") and its own punctuation. It is not a copy of `en_us`.
- **English (upside down)** (`en_ud`): Minecraft's own convention, the `en_us` text turned upside down.
- **Italian** (`it_it`): natural Italian, with the terms the Italian game uses ("fame", "saturazione", "esaurimento", "mano secondaria").

All three files carry the same twenty keys, in the same order, as the other languages. No other text changed: the twenty keys of the twenty-two languages already shipped stay as they were, so the mod now ships twenty-five languages.

### Package

- `appleskin_plus.hmod`, 3 159 443 bytes
- sha256 `10c192b3193547818495cf2ee221e201c75498e3b2e4298217ec9efd09bb1f42`
- Horizon build `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` (game 26.3), mod API 0.2
- `cargo test` and `cargo horizon-mod check` pass

### Upgrade from 1.1.0

Replace the file in Horizon's mods folder (`%APPDATA%\horizon\horizon-mods\` on Windows) or install it from the launcher's **Mods** page. Settings and worlds are untouched.

Do not enable this mod together with another AppleSkin port (Zeropainter2386's port, or `appleskin_hzn`): you would get two hunger bars.

## 1.1.0

The first published release: saturation over the hunger bar, the exhaustion underlay, the held-food preview, the estimated health, the food tooltips, the F3 entry and the original's ten settings, in twenty-two languages.
