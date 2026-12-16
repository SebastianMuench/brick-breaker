---
name: gortex-src-2-dirs-advance
description: "Work in the src +2 dirs · advance area — 37 symbols across 5 files (68% cohesion)"
---

# src +2 dirs · advance

37 symbols | 5 files | 68% cohesion

## When to Use

Use this skill when working on files in:
- `src/events.rs`
- `src/minigames/mod.rs`
- `src/minigames/pirates.rs`
- `src/power_ups/manager.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/events.rs` | PowerUpCollected, position, power_up |
| `src/minigames/mod.rs` | Expedition, Seppong, advance, game, dt, ... |
| `src/minigames/pirates.rs` | new, mutineer |
| `src/power_ups/manager.rs` | collect, now, slot, power_up, paddle_hitbox, ... |
| `src/world.rs` | effect_dt, settings, handle_collision |

## Connected Communities

- **power_ups +2 dirs** (3 cross-edges)
- **src +4 dirs · GameEvent** (1 cross-edges)
- **power_ups +1 dirs · ignite** (1 cross-edges)
- **src · toggles_filter_board_and_grill_…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-34")
explore(operation:"context", task:"understand src +2 dirs · advance", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
