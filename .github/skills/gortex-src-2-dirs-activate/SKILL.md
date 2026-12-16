---
name: gortex-src-2-dirs-activate
description: "Work in the src +2 dirs · activate area — 45 symbols across 6 files (73% cohesion)"
---

# src +2 dirs · activate

45 symbols | 6 files | 73% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/events.rs`
- `src/minigames/mod.rs`
- `src/minigames/pirates.rs`
- `src/power_ups/manager.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | is_expired, Sticky, now, PaddleEffect, expires_at, ... |
| `src/events.rs` | power_up, position, PowerUpCollected |
| `src/minigames/mod.rs` | game, 0, game, press, 0, ... |
| `src/minigames/pirates.rs` | new, mutineer |
| `src/power_ups/manager.rs` | settings, slot, entities, now, settings, ... |
| `src/world.rs` | handle_collision, effect_dt, settings |

## Connected Communities

- **power_ups +3 dirs** (3 cross-edges)
- **src · toggles_filter_board_and_grill_…** (1 cross-edges)
- **src +4 dirs · GameEvent** (1 cross-edges)
- **power_ups +1 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-32")
explore(operation:"context", task:"understand src +2 dirs · activate", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
