---
name: gortex-draw-1-dirs-travel
description: "Work in the draw +1 dirs · travel area — 37 symbols across 3 files (67% cohesion)"
---

# draw +1 dirs · travel

37 symbols | 3 files | 67% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/expedition.rs`
- `src/draw/pirates.rs`
- `src/minigames/expedition.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/expedition.rs` | input, c, g, press |
| `src/draw/pirates.rs` | input, press |
| `src/minigames/expedition.rs` | focus, input, 0, destination, delta, ... |

## Entry Points

- `src/minigames/expedition.rs::rules_preserve_the_current_move_without_spending_points`
- `src/minigames/expedition.rs::every_island_has_a_route`
- `src/minigames/expedition.rs::dead_end_closes_the_expedition_without_a_reveal`

## Connected Communities

- **minigames · legal** (7 cross-edges)
- **src +4 dirs · advance** (6 cross-edges)
- **draw +1 dirs · Layout** (4 cross-edges)
- **power_ups · offer** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-23")
explore(operation:"context", task:"understand draw +1 dirs · travel", format:"gcx")
relations(operation:"usages", target:{symbol:"src/minigames/expedition.rs::rules_preserve_the_current_move_without_spending_points"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
