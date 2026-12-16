---
name: gortex-draw-1-dirs-layout
description: "Work in the draw +1 dirs · Layout area — 117 symbols across 9 files (72% cohesion)"
---

# draw +1 dirs · Layout

117 symbols | 9 files | 72% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/arcade.rs`
- `src/draw/expedition.rs`
- `src/draw/main_menu.rs`
- `src/draw/options.rs`
- `src/draw/pirates.rs`
- `src/draw/result.rs`
- `src/draw/ui.rs`
- `src/entities.rs`
- `src/menu.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/arcade.rs` | size, viewport, bright, clear, layout, ... |
| `src/draw/expedition.rs` | i, board_camera, i, c, portrait, ... |
| `src/draw/main_menu.rs` | textures, menu_at, lang, point, t, ... |
| `src/draw/options.rs` | volume_at, layout, setting_at, layout, volume_targets_clamp_drags_and_round_to_steps, ... |
| `src/draw/pirates.rs` | t, deck, i, portrait |
| `src/draw/result.rs` | actions |
| `src/draw/ui.rs` | pause_rows, title, draw_pause, pause_choice, panel, ... |
| `src/entities.rs` | height, width, x, y, Rect |
| `src/menu.rs` | Wide, Portrait, Exit, rows, ALL, ... |

## Entry Points

- `src/draw/main_menu.rs::draw_menu`
- `src/draw/options.rs::cards_and_back_button_have_separate_hit_targets`
- `src/draw/ui.rs::pause_only_accepts_presses_on_buttons`

## Connected Communities

- **draw +3 dirs** (27 cross-edges)
- **src · page** (3 cross-edges)
- **src +1 dirs · gallery** (3 cross-edges)
- **src +1 dirs · ticks_due** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-8")
explore(operation:"context", task:"understand draw +1 dirs · Layout", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/main_menu.rs::draw_menu"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
