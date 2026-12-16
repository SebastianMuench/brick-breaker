---
name: gortex-power-ups-2-dirs
description: "Work in the power_ups +2 dirs area — 70 symbols across 9 files (64% cohesion)"
---

# power_ups +2 dirs

70 symbols | 9 files | 64% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/power_ups/heroes.rs`
- `src/power_ups/kenner.rs`
- `src/power_ups/mod.rs`
- `src/power_ups/partybox.rs`
- `src/power_ups/pool.rs`
- `src/system/collision.rs`
- `src/system/movement.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | is_held, active_hitbox, projection_contacts, new, beer_fountain_active, ... |
| `src/power_ups/heroes.rs` | fountain, telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds, advance_heroes, dt |
| `src/power_ups/kenner.rs` | player, elapsed, balls, items, balls, ... |
| `src/power_ups/mod.rs` | dt, balls, advance |
| `src/power_ups/partybox.rs` | x, only_crossed_free_balls_slow_even_when_a_frame_skips_the_ring, ball_at, a_fast_ball_can_cross_a_wave_from_behind |
| `src/power_ups/pool.rs` | catches_fast_balls_and_leaves_held_balls_alone |
| `src/system/collision.rs` | handle_top_collision, entities |
| `src/system/movement.rs` | paddle_hitbox, check_ball_out_of_bounds, balls, update_ball_position, update_ball_previous_position, ... |
| `src/world.rs` | ball_travels_the_same_distance_per_second_at_different_refresh_rates |

## Entry Points

- `src/power_ups/heroes.rs::telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds`

## Connected Communities

- **src +1 dirs · advance** (4 cross-edges)
- **draw +1 dirs · rises_holds_drains_and_refreshe…** (2 cross-edges)
- **src +1 dirs · ticks_due** (2 cross-edges)
- **power_ups +1 dirs · new** (2 cross-edges)
- **src · clamp_side_boundary_inside_world** (2 cross-edges)
- **draw +1 dirs · pulses_alternate_and_stop_after…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-32")
explore(operation:"context", task:"understand power_ups +2 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"src/power_ups/heroes.rs::telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
