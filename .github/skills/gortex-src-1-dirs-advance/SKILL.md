---
name: gortex-src-1-dirs-advance
description: "Work in the src +1 dirs · advance area — 26 symbols across 2 files (81% cohesion)"
---

# src +1 dirs · advance

26 symbols | 2 files | 81% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/power_ups/lava_lamp.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | new |
| `src/power_ups/lava_lamp.rs` | follows_the_paddle_until_release_then_wobbles_independently, hit, paddle, paddle, hit, ... |

## Entry Points

- `src/power_ups/lava_lamp.rs::refresh_preserves_cadence_and_extends_duration`
- `src/power_ups/lava_lamp.rs::ten_ticks_then_flying_wax_outlives_the_lamp`

## Connected Communities

- **power_ups +2 dirs** (3 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-33")
explore(operation:"context", task:"understand src +1 dirs · advance", format:"gcx")
relations(operation:"usages", target:{symbol:"src/power_ups/lava_lamp.rs::refresh_preserves_cadence_and_extends_duration"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
