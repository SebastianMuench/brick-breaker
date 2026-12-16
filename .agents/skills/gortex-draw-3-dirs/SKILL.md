---
name: gortex-draw-3-dirs
description: "Work in the draw +3 dirs area — 174 symbols across 13 files (79% cohesion)"
---

# draw +3 dirs

174 symbols | 13 files | 79% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/arcade.rs`
- `src/draw/expedition.rs`
- `src/draw/options.rs`
- `src/draw/pirates.rs`
- `src/draw/result.rs`
- `src/draw/sauna.rs`
- `src/draw/ui.rs`
- `src/entities.rs`
- `src/menu.rs`
- `src/minigames/expedition.rs`
- `src/minigames/pirates.rs`
- `src/power_ups/catalog.rs`
- `src/settings.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/arcade.rs` | selected, text, size, x, hover, ... |
| `src/draw/expedition.rs` | mobile_heroes, island, symbol, bits, c, ... |
| `src/draw/options.rs` | menu, lang, previous, touch_selectors_have_distinct_targets, settings, ... |
| `src/draw/pirates.rs` | t, tex, tentacle, reach, width, ... |
| `src/draw/result.rs` | action_at, lang, won, t, shadow, ... |
| `src/draw/sauna.rs` | lang, x, state, bucket, announcement, ... |
| `src/draw/ui.rs` | lang, lang, effects, sauna, h, ... |
| `src/entities.rs` | bottom |
| `src/menu.rs` | lang, lang, label, Menu, ResultAction, ... |
| `src/minigames/expedition.rs` | Desert, River, Terrain, Jungle |
| `src/minigames/pirates.rs` | reach, won |
| `src/power_ups/catalog.rs` | centered, name, lang, ItemInfo, weight, ... |
| `src/settings.rs` | lang, T, english, label, german, ... |

## Entry Points

- `src/draw/options.rs::draw_item_overview`
- `src/draw/options.rs::draw_settings`
- `src/draw/pirates.rs::draw`

## Connected Communities

- **draw +1 dirs · Layout** (50 cross-edges)
- **src · page** (7 cross-edges)
- **src +2 dirs · SettingOption** (4 cross-edges)
- **draw · draw · arcade** (3 cross-edges)
- **src +1 dirs · gallery** (3 cross-edges)
- **minigames · legal** (2 cross-edges)
- **draw +1 dirs · draw_game** (2 cross-edges)
- **src +2 dirs · GameState** (2 cross-edges)
- **power_ups +1 dirs · new** (2 cross-edges)
- **draw +1 dirs · travel** (1 cross-edges)
- **draw · world_x** (1 cross-edges)
- **src +1 dirs · ticks_due** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-9")
explore(operation:"context", task:"understand draw +3 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/options.rs::draw_item_overview"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
