---
name: gortex-src-3-dirs
description: "Work in the src +3 dirs area — 60 symbols across 13 files (52% cohesion)"
---

# src +3 dirs

60 symbols | 13 files | 52% cohesion

## When to Use

Use this skill when working on files in:
- `src/assets.rs`
- `src/draw/expedition.rs`
- `src/draw/gameplay.rs`
- `src/draw/options.rs`
- `src/draw/seppong.rs`
- `src/entities.rs`
- `src/input.rs`
- `src/menu.rs`
- `src/minigames/pirates.rs`
- `src/minigames/seppong.rs`
- `src/power_ups/catalog.rs`
- `src/power_ups/heroes.rs`
- `src/settings.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/assets.rs` | Clone |
| `src/draw/expedition.rs` | hero |
| `src/draw/gameplay.rs` | paddle_target, screen_x |
| `src/draw/options.rs` | Copy |
| `src/draw/seppong.rs` | input |
| `src/entities.rs` | release_velocity_y, release_velocity_x, paddle_offset_x, HeldBall |
| `src/input.rs` | left, release_ball, dragging, input, input, ... |
| `src/menu.rs` | PartialEq, Eq |
| `src/minigames/pirates.rs` | selected, elapsed, phase, Phase, Challenge, ... |
| `src/minigames/seppong.rs` | Zoom, Finale, Reward, Phase, Play |
| `src/power_ups/catalog.rs` | mobile, PickupArt, 0, original, 1, ... |
| `src/power_ups/heroes.rs` | Lara, Amelia, Hero, Scrooge, Nathan, ... |
| `src/settings.rs` | Normal, ItemFrequency, Low, High |

## Connected Communities

- **draw · world_x** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-17")
explore(operation:"context", task:"understand src +3 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
