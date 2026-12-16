---
name: gortex-src-1-dirs-new
description: "Work in the src +1 dirs · new area — 76 symbols across 7 files (68% cohesion)"
---

# src +1 dirs · new

76 symbols | 7 files | 68% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/levels.rs`
- `src/power_ups/heroes.rs`
- `src/power_ups/manager.rs`
- `src/power_ups/sauna.rs`
- `src/settings.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | release_from_paddle |
| `src/levels.rs` | block_rect, row, column, columns |
| `src/power_ups/heroes.rs` | release, balls, i, piercing_is_shared_by_real_balls_only, targets, ... |
| `src/power_ups/manager.rs` | beer_fountain_end_time, partybox, rainbow_mode_end_time, entities, beamer_remaining, ... |
| `src/power_ups/sauna.rs` | heat, dt, active, release_drop, caught, ... |
| `src/settings.rs` | drop_chance |
| `src/world.rs` | immediate_heroes_finish_short_boards, grid, balls, partybox_stretches_bonuses_only_while_free_balls_are_slow, blocks, ... |

## Entry Points

- `src/power_ups/manager.rs::simultaneous_boxes_allow_other_items_to_apply_in_order`
- `src/power_ups/sauna.rs::only_surviving_bricks_drip_and_last_drop_can_score_after_expiry`
- `src/power_ups/sauna.rs::refresh_preserves_progress_and_every_third_catch_launches_from_bottle`
- `src/world.rs::partybox_stretches_bonuses_only_while_free_balls_are_slow`
- `src/power_ups/heroes.rs::piercing_is_shared_by_real_balls_only`

## Connected Communities

- **power_ups +3 dirs** (15 cross-edges)
- **src +4 dirs · advance** (6 cross-edges)
- **src +2 dirs · activate** (3 cross-edges)
- **power_ups +1 dirs** (2 cross-edges)
- **src +1 dirs · ticks_due** (1 cross-edges)
- **power_ups · HeroEffects** (1 cross-edges)
- **power_ups · after_movement** (1 cross-edges)
- **src · toggles_filter_board_and_grill_…** (1 cross-edges)
- **system +2 dirs** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-37")
explore(operation:"context", task:"understand src +1 dirs · new", format:"gcx")
relations(operation:"usages", target:{symbol:"src/power_ups/manager.rs::simultaneous_boxes_allow_other_items_to_apply_in_order"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
