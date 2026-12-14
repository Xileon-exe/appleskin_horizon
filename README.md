# AppleSkin + for Horizon

AppleSkin + is the complete [AppleSkin](https://github.com/squeek502/AppleSkin) experience for
[Horizon](https://github.com/horizon-rust/horizon): the food numbers vanilla keeps hidden, drawn on
the HUD and in tooltips. It is a client-side WebAssembly mod (`.hmod`).

- Published version: **1.1.1**
- Release: <https://github.com/Xileon-exe/appleskin_horizon/releases/tag/v1.1.1>
- File: `appleskin_plus.hmod` (3 159 443 bytes, sha256
  `10c192b3193547818495cf2ee221e201c75498e3b2e4298217ec9efd09bb1f42`)
- Source tree: **1.1.2**, not released yet. It translates the ten tooltips that were still in
  English in `cs_cz`, `hy_am`, `ko_kr`, `pl_pl`, `ru_ru`, `tr_tr` and `uk_ua`; the download links
  above still point at the published 1.1.1.

## What it does

Vanilla shows twenty hunger points and says nothing about saturation, exhaustion, the food in your
hand or what it will do for your health. This port follows AppleSkin's own logic for all of it.

- **Saturation** over the hunger bar, half an icon per point, filling right to left as the hunger
  icons do.
- **Exhaustion** as the original's dithered underlay behind the hunger bar.
- **Held-food preview**: what the food in your hand (the off hand when the main hand holds nothing
  edible) would restore - hunger, saturation and the estimated health. It flashes as in the original
  and shakes with vanilla's icon animation.
- **Food tooltips**: hunger, saturation and the effect, with the atlas icons, always or with SHIFT
  held.
- **F3 screen**: one entry gives hunger, saturation and exhaustion.
- **Estimated health** follows the world's rules and the difficulty when the server sends them.

## Install

Install it from the launcher's **Mods** page, or put the file into Horizon's mods folder by hand:

1. Download [`appleskin_plus.hmod`](https://github.com/Xileon-exe/appleskin_horizon/releases/download/v1.1.1/appleskin_plus.hmod)
   from the [v1.1.1 release](https://github.com/Xileon-exe/appleskin_horizon/releases/tag/v1.1.1).
2. Put it into Horizon's mods folder. On Windows that is `%APPDATA%\horizon\horizon-mods\`.
3. Start Horizon and enable **AppleSkin +** in **Options > Mods**.
4. Join a world or a server. Nothing needs to be installed on the server.

The package is WebAssembly, so the launcher does not ask for the native-code approval and nothing is
recompiled on your computer.

## Settings

All ten settings of the original, with its names and defaults, plus this port's own numbers option,
on the mod's page in **Options > Mods**. Each one has its tooltip and its translated label, and the
master switch does too: its label used to be missing from every language, so it showed its raw key.

| Setting | Default | What it does |
| --- | --- | --- |
| Enable AppleSkin | on | The master switch: off, no overlay, tooltip line or F3 line is drawn. |
| Show food values in tooltip | on | Food values in a food's tooltip while you hold SHIFT. |
| Always show food values in tooltip | on | The same values without holding SHIFT. |
| Show hunger and saturation as numbers | off | The tooltip shows `Hunger: +8` in green and `Saturation: +12.8` in gold, with no icons. Off, the tooltip keeps its icons. |
| Show saturation overlay | on | Saturation over the hunger bar. |
| Show hunger restored from held food | on | The held-food preview on the hunger bar. |
| Show overlays for food in off-hand | on | The same preview for the off hand. |
| Show exhaustion underlay | on | The exhaustion strip behind the hunger bar. |
| Show estimated health overlay | on | The health the held food would give, on the hearts. |
| Animate HUD icons to match Minecraft | on | Shake the preview icons as vanilla shakes its own. |
| Show food values in Debug Screen | on | The F3 entry. |
| Max alpha of flashing HUD icons | 0.65 | How visible the flashing icons get, 0.0 to 1.0. |

The labels and their tooltips ship in twenty-five languages: Czech, German, English (United Kingdom
and Minecraft's upside-down variant), seven Spanish variants, French, Armenian, Italian, Japanese,
Korean, Polish, Brazilian Portuguese, Russian, Turkish, Ukrainian, Vietnamese, Simplified Chinese and
Traditional Chinese.

## Multiplayer and known limits

- An optional payload channel (`appleskin:food_sync`) brings the server's exhaustion, saturation and
  the two rules the health estimate needs. It is optional: a peer without it still joins.
- Without that synchronisation, exhaustion shows only where the client knows the value, and the
  estimated health assumes natural regeneration is on and the world is not peaceful.
- Food a server has customised shows the default values, because the client sees the default
  component.
- The mod is client-side only (`side = "client"`) and changes nothing in the world.

## Compared with the other AppleSkin ports

| | **AppleSkin + 1.1.1** (this port) | AppleSkin (Horizon) `appleskin_hzn` 0.2.1 | appleskin-horizon 0.2.0 |
| --- | --- | --- | --- |
| Package | WebAssembly `.hmod`, installed by the launcher, no native-code approval | native mod, built by the launcher, native-code approval | native mod, native-code approval and a Build step |
| Saturation on the hunger bar | yes | yes | yes |
| Exhaustion strip | yes, and the server can send the true value | no | yes, single player only |
| Held-food preview | yes | no | yes |
| Estimated health | yes, with the world's rules and the difficulty | no | yes, with fixed rules |
| Food values in tooltips | yes, always or with SHIFT | yes (`Hunger +N`, `Saturation +N.N`) | no |
| F3 entry | yes | no | no |
| Settings | the original's ten, each with a tooltip, plus a numbers option | three | four |
| Languages | 25 | English labels | 2 (English, Russian) |
| Licence | The Unlicense | MIT | MIT |

The three ports are independent. `appleskin_hzn` is a native Rust implementation by Jorungandr;
appleskin-horizon 0.2.0 is Zeropainter2386's rewrite on the mod API. This port follows AppleSkin's
own code and keeps its ten settings, so a player who knows the original finds the same switches.

## Build

```sh
cargo horizon-mod build --wasm
cargo horizon-mod check
```

The package lands in `target/horizon-mod/appleskin_plus.hmod`.

## Licence and credits

This port is released under **The Unlicense**, the same as the original.

- Original mod: **AppleSkin** by **squeek502** and contributors -
  <https://github.com/squeek502/AppleSkin>, The Unlicense (public domain).
- Horizon port: **Xileon-exe**.

The port follows the original's behaviour and logic (flash, offsets, estimated health,
synchronisation) and ships its `icons.png` artwork, which The Unlicense allows without conditions;
the credit is given as a courtesy in [`NOTICE.md`](NOTICE.md) and in the package. The full licence
text is in [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang, Microsoft, squeek502 or the Horizon team. Minecraft
assets are not included: players bring their own copy of the game.

## 1.1.3: the numbers in the tooltip

A food's tooltip showed its icons only. Each row now carries its value under it, through the
translation keys `appleskin.tooltip.hunger` and `appleskin.tooltip.saturation`, which the mod ships
in every locale it supports: the hunger it restores, then the saturation, both as numbers. The
tooltip still follows its two settings: always, or only while SHIFT is held.

## The mod list's name and description

Horizon's Mods screen reads `name` and `description` from the manifest as plain text: a value that
looks like a translation key is shown as that key (tested in game), and the manifest has no field
for a per-locale name or description. This mod's entry in that list therefore stays in the
manifest's language whatever the game language; its settings screen and its own GUI follow the game
language through `assets/<id>/lang/`, which is where its 24 locales live.
