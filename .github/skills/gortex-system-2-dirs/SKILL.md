---
name: gortex-system-2-dirs
description: "Work in the system +2 dirs area — 78 symbols across 4 files (85% cohesion)"
---

# system +2 dirs

78 symbols | 4 files | 85% cohesion

## When to Use

Use this skill when working on files in:
- `src/entities.rs`
- `src/power_ups/heroes.rs`
- `src/system/block_contact.rs`
- `src/system/collision.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/entities.rs` | frame_time, is_held, delta_time, update, new, ... |
| `src/power_ups/heroes.rs` | spend_pierce |
| `src/system/block_contact.rs` | bounce, ball |
| `src/system/collision.rs` | reinforced_board, sticky_active, paddle_velocity_x, calculate_paddle_bounce_velocity, normal_paddle_collision_keeps_existing_bounce_behavior, ... |

## Entry Points

- `src/system/collision.rs::contacts_follow_each_ball_through_loss_hold_and_release`

## Connected Communities

- **power_ups +2 dirs** (3 cross-edges)
- **src +1 dirs · new** (2 cross-edges)
- **src +4 dirs · GameEvent** (2 cross-edges)
- **power_ups +3 dirs** (1 cross-edges)
- **src +1 dirs · new_board** (1 cross-edges)
- **draw +1 dirs · draw_game** (1 cross-edges)
- **system · Contact** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-47")
explore(operation:"context", task:"understand system +2 dirs", format:"gcx")
relations(operation:"usages", target:{symbol:"src/system/collision.rs::contacts_follow_each_ball_through_loss_hold_and_release"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
