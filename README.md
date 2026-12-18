<div align="center">

<img src="icon.png" width="96" alt="AppleSkin Plus icon">

# AppleSkin Plus

[![Horizon](https://img.shields.io/badge/Horizon-26.3-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.3-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--13%207ec3f5b-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-1.1.4-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/appleskin_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-Unlicense-blue?style=flat-square)](LICENSE)

**Saturation, exhaustion, held-food previews, estimated health and food tooltips for the Horizon client.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Multiplayer](#multiplayer) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

AppleSkin Plus is a client mod for Horizon, the Minecraft: Java Edition 26.3 client written in Rust. It is a port of [AppleSkin](https://github.com/squeek502/AppleSkin) by squeek502.

Minecraft shows your hunger. It hides **saturation**, the buffer that decides how quickly you regenerate, and **exhaustion**, the hidden counter that drains saturation. The mod puts both on the HUD and in tooltips, and shows what the food in your hand is really worth. It is for players who plan a fight, a farm or a long walk and want to know what their next meal will do.

## What it does

### On the hunger bar

Saturation is drawn as golden outlines over the hunger icons it covers, and exhaustion as a dithered underlay behind the bar, as the original draws them. The overlays follow the game's own animation, so they shake with the vanilla icons when you take a hit.

### The food in your hand

The food you hold is previewed as a pulsing set of hunger and saturation icons, with the health it would restore on top of your health bar. When the main hand holds nothing edible, the off hand is used. The preview uses the game's own food rules, the difficulty and the world's regeneration settings.

### In tooltips

Every food item can show its hunger, its saturation and its effect in its tooltip, with the mod's own icon rows. An option shows the values as numbers instead. Choose always, or only while `SHIFT` is held.

### On the debug screen

The F3 screen gains a compact `hunger, sat, exh` line, so you can read the exact values while you test.

## Why this port

- **The stack's own values.** The tooltip and the held-food preview read the food component of the stack that is shown, and fall back to the item's default values only when the stack carries none, which is what the original does.
- **The original's ten settings and defaults.** Each one keeps the original's name, default and tooltip, and its label is translated: 25 language files ship in the package.
- **The HUD follows the game.** The overlays are HUD layers placed from the hunger bar's own position, so another mod that moves the bar moves the overlays with it.
- **Optional server channel.** With the mod on both sides, a payload channel (`appleskin:food_sync`) carries the server's exhaustion, saturation and the two rules the estimate needs. Without it, the client estimates from what the game sends.
- **Tested.** 42 unit tests cover the food components (vanilla, modded, non-food and missing data), the food maths, the health estimate, the icon offsets, the tooltip payload and the sync messages; they need no game.

Known limit: an item whose food values a data pack or another mod changed can still show its default values in the tooltip and the preview.

## Install

1. Download `appleskin_plus.hmod` from the [releases page](https://github.com/Xileon-exe/appleskin_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **AppleSkin Plus** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package is compiled against the pinned Nightly, Horizon build `7ec3f5b` (Nightly 2026-12-13). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

Open **Options → Mods → AppleSkin Plus** in game. Every toggle is on by default except the numbers in tooltips, and the flash alpha starts at `0.65`.

| Setting | Default | What it does |
| --- | --- | --- |
| Enable AppleSkin | On | Turns the mod off completely, overlays and tooltips included. |
| Show food values in tooltip | On | Shows the food values while `SHIFT` is held. |
| Always show food values in tooltip | On | Shows the food values without holding `SHIFT`. |
| Show hunger and saturation as numbers | Off | Writes the values as numbers instead of the icon rows. |
| Show saturation overlay | On | Draws saturation over the hunger bar. |
| Show hunger restored from held food | On | Previews the hunger the held food would restore. |
| Show overlays for food in off-hand | On | Allows the preview when the food is in the off hand. |
| Show exhaustion underlay | On | Draws the exhaustion strip under the hunger bar. |
| Show estimated health overlay | On | Shows the health the held food could restore. |
| Animate HUD icons to match Minecraft | On | Makes the overlays shake with the vanilla icons. |
| Show food values in Debug Screen | On | Adds the food line to F3. |
| Max alpha of flashing HUD icons | `0.65` | How visible the pulsing held-food preview is, from 0 to 1 in steps of 0.05. |

## Multiplayer

The mod is optional on both sides.

| Server | Client | Result |
| --- | --- | --- |
| Vanilla | With AppleSkin Plus | Connects normally; saturation and exhaustion are estimated from what the game sends. |
| With the sync mod | With AppleSkin Plus | The server's exhaustion, saturation and the two rules the health estimate needs are sent to the client. |
| Without the mod | With AppleSkin Plus | Connects normally; the client estimates on its own. |

Some servers disallow HUD mods and may treat this one as a cheat: check their rules before you play.

## Development

```sh
cargo horizon-mod build --wasm
```

This writes `target/horizon-mod/appleskin_plus.hmod`. `cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 42 unit tests; they need no game and no host.

The build is pinned to Horizon `7ec3f5b`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/lib.rs     the hooks: HUD layers, tooltips, the F3 line and the settings
src/logic.rs   pure rules: food maths, the health estimate, the icon offsets
assets/appleskin/  the HUD sheet, the tooltip icons and the settings text (25 files)
horizon-mod.toml   mod manifest and the package pin
Cargo.toml         Rust crate and pinned SDK build
```

## Contributors

- **[Xileon-exe](https://github.com/Xileon-exe)**: the Horizon port, its settings, its sync channel and its documentation.
- **[squeek502](https://github.com/squeek502)** and contributors: the original AppleSkin.

## Credits

- **Original mod:** AppleSkin by [squeek502](https://github.com/squeek502) and contributors, [squeek502/AppleSkin](https://github.com/squeek502/AppleSkin), released under **The Unlicense**. The port keeps the original's `icons.png` artwork under that licence and credits the original in `NOTICE.md`.

See [`NOTICE.md`](NOTICE.md) for the full attribution.

## Licence

**The Unlicense** (public domain). See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, squeek502 or the Horizon team.
