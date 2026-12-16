---
name: gortex-draw-1-dirs-gametextures
description: "Work in the draw +1 dirs · GameTextures area — 29 symbols across 3 files (78% cohesion)"
---

# draw +1 dirs · GameTextures

29 symbols | 3 files | 78% cohesion

## When to Use

Use this skill when working on files in:
- `src/assets.rs`
- `src/draw/background.rs`
- `src/draw/pirates.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/assets.rs` | paddle, toast_sheet, ball, block, fire_ball_effects, ... |
| `src/draw/background.rs` | level, draw, 0, time, heat, ... |
| `src/draw/pirates.rs` | load, plank, crew, Art |

## Entry Points

- `src/draw/background.rs::Rooms.draw`

## Connected Communities

- **power_ups · Icon** (1 cross-edges)
- **draw +1 dirs · rises_holds_drains_and_refreshe…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-4")
explore(operation:"context", task:"understand draw +1 dirs · GameTextures", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/background.rs::Rooms.draw"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
