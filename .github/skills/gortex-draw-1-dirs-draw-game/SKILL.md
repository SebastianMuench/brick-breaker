---
name: gortex-draw-1-dirs-draw-game
description: "Work in the draw +1 dirs · draw_game area — 23 symbols across 7 files (57% cohesion)"
---

# draw +1 dirs · draw_game

23 symbols | 7 files | 57% cohesion

## When to Use

Use this skill when working on files in:
- `src/assets.rs`
- `src/draw/beamer.rs`
- `src/draw/gameplay.rs`
- `src/draw/lava_lamp.rs`
- `src/draw/particles.rs`
- `src/draw/sauna.rs`
- `src/entities.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/assets.rs` | power_up, power_up |
| `src/draw/beamer.rs` | draw_beamer, game |
| `src/draw/gameplay.rs` | game, get_color, draw_player, game, game, ... |
| `src/draw/lava_lamp.rs` | lamp, w, x, draw_blobs, y, ... |
| `src/draw/particles.rs` | item, glow |
| `src/draw/sauna.rs` | aspect, drops, state |
| `src/entities.rs` | projection_x |

## Entry Points

- `src/draw/gameplay.rs::draw_game`

## Connected Communities

- **power_ups +1 dirs · new** (3 cross-edges)
- **power_ups +2 dirs** (2 cross-edges)
- **draw +1 dirs · pulses_alternate_and_stop_after…** (1 cross-edges)
- **draw +1 dirs · rises_holds_drains_and_refreshe…** (1 cross-edges)
- **draw +3 dirs** (1 cross-edges)
- **power_ups · advance · mod** (1 cross-edges)
- **src +1 dirs · new_board** (1 cross-edges)
- **system +2 dirs · Paddle** (1 cross-edges)
- **draw · draw_kenner** (1 cross-edges)
- **draw +1 dirs · draw_toast** (1 cross-edges)
- **draw · draw · arcade** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-38")
explore(operation:"context", task:"understand draw +1 dirs · draw_game", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/gameplay.rs::draw_game"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
