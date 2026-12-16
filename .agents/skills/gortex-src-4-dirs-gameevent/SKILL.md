---
name: gortex-src-4-dirs-gameevent
description: "Work in the src +4 dirs · GameEvent area — 95 symbols across 10 files (77% cohesion)"
---

# src +4 dirs · GameEvent

95 symbols | 10 files | 77% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/particles.rs`
- `src/draw/sauna.rs`
- `src/entities.rs`
- `src/events.rs`
- `src/minigames/seppong.rs`
- `src/power_ups/partybox.rs`
- `src/power_ups/toast.rs`
- `src/system/collision.rs`
- `src/system/movement.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/particles.rs` | dt, next_level_starts_without_particles, wall, reset, event, ... |
| `src/draw/sauna.rs` | face, time, brick, eyes, aspect |
| `src/entities.rs` | BlockCoordinates, power_up, height, y, y, ... |
| `src/events.rs` | BallMoved, LevelCleared, from, 0, WebShot, ... |
| `src/minigames/seppong.rs` | tick, i, events, input, brick |
| `src/power_ups/partybox.rs` | step, next_wave |
| `src/power_ups/toast.rs` | dt, clinks_within |
| `src/system/collision.rs` | update_lava_lamp, x, block, power_up, hit_block, ... |
| `src/system/movement.rs` | pickups, update_falling_power_ups_position |
| `src/world.rs` | effect_dt, automatic, board_aspect, settings, update_entities |

## Entry Points

- `src/draw/particles.rs::overlapping_bursts_are_bounded_and_expire`
- `src/draw/particles.rs::only_breaks_can_trigger_a_single_final_burst`

## Connected Communities

- **draw · Shape** (10 cross-edges)
- **src +4 dirs · advance** (5 cross-edges)
- **power_ups +2 dirs** (4 cross-edges)
- **system +2 dirs · assert_approx_eq** (1 cross-edges)
- **system · Contact** (1 cross-edges)
- **power_ups · HeroEffects** (1 cross-edges)
- **power_ups +1 dirs · new** (1 cross-edges)
- **src · clamp_side_boundary_inside_world** (1 cross-edges)
- **power_ups · after_movement** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-16")
explore(operation:"context", task:"understand src +4 dirs · GameEvent", format:"gcx")
relations(operation:"usages", target:{symbol:"src/draw/particles.rs::overlapping_bursts_are_bounded_and_expire"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
