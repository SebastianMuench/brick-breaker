---
name: gortex-system-2-dirs-assert-approx-eq
description: "Work in the system +2 dirs · assert_approx_eq area — 73 symbols across 4 files (88% cohesion)"
---

# system +2 dirs · assert_approx_eq

73 symbols | 4 files | 88% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/power_ups/heroes.rs`
- `src/system/block_contact.rs`
- `src/system/collision.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | timer, frame_time, frame_count, frame_time, frame_count, ... |
| `src/power_ups/heroes.rs` | spend_pierce |
| `src/system/block_contact.rs` | bounce, ball |
| `src/system/collision.rs` | moving_right_adds_rightward_ball_velocity, corner_near_miss_does_not_count_as_a_hit, simultaneous_balls_each_damage_the_brick, mirror_uses_position_before_real_bounce, speed, ... |

## Entry Points

- `src/system/collision.rs::contacts_follow_each_ball_through_loss_hold_and_release`

## Connected Communities

- **power_ups +2 dirs** (8 cross-edges)
- **src +4 dirs · GameEvent** (2 cross-edges)
- **src +1 dirs · release** (1 cross-edges)
- **src +1 dirs · new_board** (1 cross-edges)
- **power_ups +1 dirs · new** (1 cross-edges)
- **draw +1 dirs · draw_game** (1 cross-edges)
- **system · Contact** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-49")
explore(operation:"context", task:"understand system +2 dirs · assert_approx_eq", format:"gcx")
relations(operation:"usages", target:{symbol:"src/system/collision.rs::contacts_follow_each_ball_through_loss_hold_and_release"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
