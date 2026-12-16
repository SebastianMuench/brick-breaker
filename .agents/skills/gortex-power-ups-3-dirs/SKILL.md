---
name: gortex-power-ups-3-dirs
description: "Work in the power_ups +3 dirs area — 88 symbols across 11 files (74% cohesion)"
---

# power_ups +3 dirs

88 symbols | 11 files | 74% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/fountain.rs`
- `src/entities.rs`
- `src/levels.rs`
- `src/power_ups/heroes.rs`
- `src/power_ups/kenner.rs`
- `src/power_ups/lava_lamp.rs`
- `src/power_ups/partybox.rs`
- `src/power_ups/pool.rs`
- `src/system/collision.rs`
- `src/system/movement.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/fountain.rs` | game, draw_beer_fountain, tint |
| `src/entities.rs` | mobile_sprite_matches_the_paddle_hitbox_within_one_pixel, active_hitbox, upright_beer_bottle_rect, beer_fountain_hitbox, height, ... |
| `src/levels.rs` | brick_area_height, mobile |
| `src/power_ups/heroes.rs` | advance_heroes, fountain, dt, telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds |
| `src/power_ups/kenner.rs` | steer, player, fountain, aims_at_upright_bottle_and_respects_boundary, balls, ... |
| `src/power_ups/lava_lamp.rs` | paddle, paddle, hit, Blob, paddle, ... |
| `src/power_ups/partybox.rs` | ball_at, a_fast_ball_can_cross_a_wave_from_behind, x, only_crossed_free_balls_slow_even_when_a_frame_skips_the_ring |
| `src/power_ups/pool.rs` | catches_fast_balls_and_leaves_held_balls_alone |
| `src/system/collision.rs` | beer_fountain_hitbox_is_centered_on_paddle, entities, handle_paddle_collision, fountain |
| `src/system/movement.rs` | grid, player, update_player_position, board_aspect |
| `src/world.rs` | items, level, grid, for_level, drop_chance, ... |

## Entry Points

- `src/entities.rs::mobile_sprite_matches_the_paddle_hitbox_within_one_pixel`
- `src/power_ups/lava_lamp.rs::refresh_preserves_cadence_and_extends_duration`
- `src/power_ups/heroes.rs::telekinesis_releases_sticky_multiball_and_stops_pulling_after_ten_seconds`
- `src/power_ups/lava_lamp.rs::ten_ticks_then_flying_wax_outlives_the_lamp`

## Connected Communities

- **system +2 dirs** (4 cross-edges)
- **power_ups +2 dirs** (3 cross-edges)
- **draw +3 dirs** (2 cross-edges)
- **src · clamp_side_boundary_inside_world** (2 cross-edges)
- **src +1 dirs · new** (2 cross-edges)
- **draw +1 dirs · rises_holds_drains_and_refreshe…** (2 cross-edges)
- **src +1 dirs · ticks_due** (2 cross-edges)
- **draw +1 dirs · pulses_alternate_and_stop_after…** (1 cross-edges)
- **src · assert_approx_eq** (1 cross-edges)
- **src +1 dirs · new_board** (1 cross-edges)
- **power_ups · offer** (1 cross-edges)
- **src +2 dirs · activate** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-31")
explore(operation:"context", task:"understand power_ups +3 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"src/entities.rs::mobile_sprite_matches_the_paddle_hitbox_within_one_pixel"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
