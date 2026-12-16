---
name: gortex-src-1-dirs-ticks-due
description: "Work in the src +1 dirs · ticks_due area — 27 symbols across 3 files (72% cohesion)"
---

# src +1 dirs · ticks_due

27 symbols | 3 files | 72% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/options.rs`
- `src/settings.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/options.rs` | row, speed_icons_have_separate_touch_targets, selected, speed_slot, draw_speed, ... |
| `src/settings.rs` | multiplier, Slow, GameSpeed, ALL, Fast, ... |
| `src/world.rs` | new, next_speed_increase_time, speed_scales_live_ticks_independently_of_refresh_rate, clock_keeps_partial_ticks_without_replaying_long_stalls, now, ... |

## How to Explore

```
analyze(operation:"communities", id:"community-52")
explore(operation:"context", task:"understand src +1 dirs · ticks_due", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
