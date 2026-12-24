<div align="center">

<img src="icon.png" width="96" alt="AppleSkin Plus icon">

# AppleSkin Plus

[![Horizon](https://img.shields.io/badge/Horizon-26.4.1-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.4.1-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--23%204d72ee1-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-2.0.1-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/appleskin_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-Unlicense-blue?style=flat-square)](LICENSE)

**Saturation, exhaustion, held-food previews, estimated health and food tooltips for the Horizon client.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Multiplayer](#multiplayer) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

AppleSkin Plus is a client mod for Horizon, the Minecraft: Java Edition 26.4.1 client written in Rust. It is a port of [AppleSkin](https://github.com/squeek502/AppleSkin) by squeek502.

Minecraft shows your hunger. It hides **saturation**, the buffer that decides how quickly you regenerate, and **exhaustion**, the hidden counter that drains saturation. The mod puts both on the HUD and in tooltips, and shows what the food in your hand is really worth. It is for players who plan a fight, a farm or a long walk and want to know what their next meal will do.

## What it does

### On the hunger bar

Saturation is drawn as golden outlines over the hunger icons it covers, and exhaustion as a dithered underlay behind the bar, as the original draws them. The overlays follow the game's own animation, so they shake with the vanilla icons when you take a hit.

### The food in your hand

The food you hold is previewed as a pulsing set of hunger and saturation icons, with the health it would restore on top of your health bar. When the main hand holds nothing edible, the off hand is used. The preview uses the game's own food rules, the difficulty and the world's regeneration settings.

### In tooltips

Every food item can show its hunger, its saturation and its effect in its tooltip, with the mod's own icon rows. An option adds the values as numbers below the icons. Choose always, or only while `SHIFT` is held.

### On the debug screen

The F3 screen gains a compact `hunger, sat, exh` line, so you can read the exact values while you test.

## Why this port

- **The stack's own values.** The tooltip and both hands use the stack’s `minecraft:food` component. An explicit removal disables the food preview. A stack with food can show a preview even if the base item is a stick. The mod only displays information. The game still decides whether the item can be eaten.
- **The original's ten settings and defaults.** Each one keeps the original's name, default and tooltip, and its label is translated: 25 language files ship in the package.
- **The HUD follows the game.** The overlays are HUD layers placed from the hunger bar's own position, so another mod that moves the bar moves the overlays with it.
- **Optional server channel.** With the mod on both sides, a payload channel (`appleskin:food_sync`) carries the server's exhaustion, saturation and the two rules the estimate needs. Without it, the client estimates from what the game sends.
- **Tested.** 62 unit tests cover the food components (vanilla, modded, negative and mixed values, extremes, non-food and missing data), the food maths, the negative-value rules (signs, rounding, loss rows, notes, HUD previews), the health estimate, the icon offsets, the tooltip payload, the creative screen's hovered slot and the sync messages. They run without the game.

### Modified stacks on Nightly `c666da0`

Horizon can drop `minecraft:food` when sending an inventory stack to the client, even in single player. AppleSkin Plus 2.0.1 asks the integrated server for the food values of the held stacks and the hovered menu slot (survival inventory, container screens, and the creative screen's inventory and hotbar slots) over two optional channels (`appleskin:query_food` and `appleskin:stack_food`). The client checks the slot, item and count before using the reply. Values refresh on selection changes and every four client ticks, so a change to the same stack can take a moment to appear.

The creative catalog grid is not a menu slot; its stacks are sent with their components, so the tooltip reads them directly. If the server lacks these channels or the screen has no accessible menu slot, the mod uses the components Horizon supplies and then the item defaults. It cannot recover an override missing from both sources.

To check this, compare a plain apple with `/give @s minecraft:apple[minecraft:food={nutrition:9,saturation:18.0f}]`, in the survival inventory and in the creative screen's Inventory tab. With numbers enabled the tooltips should show `+4 / +2.4` and `+9 / +18`; a stick with a food component shows its own values instead of nothing. Starting at 12 hunger, the previews should reach 16 and 20 respectively. Saturation cannot exceed the resulting hunger level. A food with negative values keeps its sign (`-2 / -1`), shows a white-outline drumstick row for lost hunger and a red saturation row, and keeps a minus sign in the note past ten icons (`x-11`); a tiny loss that rounds to zero prints `-0`.

## Install

1. Download `appleskin_plus.hmod` from the [releases page](https://github.com/Xileon-exe/appleskin_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **AppleSkin Plus** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package is compiled against the pinned Nightly, Horizon build `4d72ee1` (Nightly 2026-12-23). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

Open **Options → Mods → AppleSkin Plus** in game. Every toggle is on by default except the numbers in tooltips, and the flash alpha starts at `0.65`.

| Setting | Default | What it does |
| --- | --- | --- |
| Enable AppleSkin | On | Turns the mod off completely, overlays and tooltips included. |
| Show food values in tooltip | On | Shows the food values while `SHIFT` is held. |
| Always show food values in tooltip | On | Shows the food values without holding `SHIFT`. |
| Show hunger and saturation as numbers | Off | Adds numbers below the icon rows. |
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

This writes `target/horizon-mod/appleskin_plus.hmod`. `cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 62 unit tests using the SDK test host.

The build is pinned to Horizon `4d72ee1`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/lib.rs     the hooks: HUD layers, tooltips, the F3 line and the settings
src/stack_food.rs   stack components and optional server queries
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
