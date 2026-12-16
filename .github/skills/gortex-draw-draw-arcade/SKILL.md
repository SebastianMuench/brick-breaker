---
name: gortex-draw-draw-arcade
description: "Work in the draw · draw · arcade area — 28 symbols across 3 files (66% cohesion)"
---

# draw · draw · arcade

28 symbols | 3 files | 66% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/arcade.rs`
- `src/draw/gameplay.rs`
- `src/draw/seppong.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/arcade.rs` | center, y, pixel_title_at, title, unit |
| `src/draw/gameplay.rs` | board_aspect, set_game_camera |
| `src/draw/seppong.rs` | game, center, c, radius, center, ... |

## Entry Points

- `src/draw/seppong.rs::draw`

## Connected Communities

- **draw +3 dirs** (12 cross-edges)
- **draw · world_x** (4 cross-edges)
- **draw +1 dirs · draw_game** (1 cross-edges)
- **draw +1 dirs · Layout** (1 cross-edges)
- **src +2 dirs · GameState** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-12")
explore(operation:"context", task:"understand draw · draw · arcade", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/seppong.rs::draw"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
