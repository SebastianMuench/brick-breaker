---
name: gortex-power-ups-1-dirs-new
description: "Work in the power_ups +1 dirs · new area — 59 symbols across 5 files (66% cohesion)"
---

# power_ups +1 dirs · new

59 symbols | 5 files | 66% cohesion

## When to Use

Use this skill when working on files in:
- `src/levels.rs`
- `src/power_ups/heroes.rs`
- `src/power_ups/manager.rs`
- `src/power_ups/sauna.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/levels.rs` | column, columns, brick_area_height, block_rect, mobile, ... |
| `src/power_ups/heroes.rs` | e, piercing_is_shared_by_real_balls_only, targets, apply, i, ... |
| `src/power_ups/manager.rs` | kenner_skips_an_unreachable_drop_and_catches_the_next_one, simultaneous_boxes_allow_other_items_to_apply_in_order |
| `src/power_ups/sauna.rs` | entities, only_surviving_bricks_drip_and_last_drop_can_score_after_expiry, entities, splash, drops, ... |
| `src/world.rs` | grid, heroes, level, GameEntities, grid, ... |

## Entry Points

- `src/power_ups/manager.rs::simultaneous_boxes_allow_other_items_to_apply_in_order`
- `src/power_ups/sauna.rs::only_surviving_bricks_drip_and_last_drop_can_score_after_expiry`
- `src/power_ups/sauna.rs::refresh_preserves_progress_and_every_third_catch_launches_from_bottle`
- `src/power_ups/heroes.rs::piercing_is_shared_by_real_balls_only`
- `src/world.rs::lava_breaks_the_last_brick_one_hit_at_a_time_and_drops_its_item`

## Connected Communities

- **power_ups +2 dirs** (11 cross-edges)
- **src +4 dirs · advance** (3 cross-edges)
- **src +2 dirs · advance** (2 cross-edges)
- **src +1 dirs · release** (2 cross-edges)
- **power_ups · offer** (1 cross-edges)
- **power_ups · HeroEffects** (1 cross-edges)
- **system +2 dirs · Paddle** (1 cross-edges)
- **src +1 dirs · advance** (1 cross-edges)
- **src +1 dirs · new_board** (1 cross-edges)
- **system +2 dirs · assert_approx_eq** (1 cross-edges)
- **power_ups +1 dirs · ignite** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-39")
explore(operation:"context", task:"understand power_ups +1 dirs · new", format:"gcx")
relations(operation:"usages", target:{symbol:"src/power_ups/manager.rs::simultaneous_boxes_allow_other_items_to_apply_in_order"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
