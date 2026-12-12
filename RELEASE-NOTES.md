# Release notes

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
