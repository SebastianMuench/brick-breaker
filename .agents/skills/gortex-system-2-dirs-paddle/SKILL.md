---
name: gortex-system-2-dirs-paddle
description: "Work in the system +2 dirs · Paddle area — 44 symbols across 4 files (74% cohesion)"
---

# system +2 dirs · Paddle

44 symbols | 4 files | 74% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/fountain.rs`
- `src/entities.rs`
- `src/system/collision.rs`
- `src/system/movement.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/fountain.rs` | draw_beer_fountain, game, tint |
| `src/entities.rs` | update_paddle_effects, height, base_height, center_x, now, ... |
| `src/system/collision.rs` | handle_beer_fountain_collision, entities, handle_paddle_collision, beer_fountain_hitbox_is_centered_on_paddle, fountain, ... |
| `src/system/movement.rs` | board_aspect, grid, update_player_position, player |

## Entry Points

- `src/entities.rs::mobile_sprite_matches_the_paddle_hitbox_within_one_pixel`

## Connected Communities

- **power_ups +2 dirs** (4 cross-edges)
- **system +2 dirs · assert_approx_eq** (3 cross-edges)
- **draw +3 dirs** (2 cross-edges)
- **power_ups +1 dirs · new** (1 cross-edges)
- **src +1 dirs · advance** (1 cross-edges)
- **src · assert_approx_eq** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-14")
explore(operation:"context", task:"understand system +2 dirs · Paddle", format:"gcx")
relations(operation:"usages", target:{symbol:"src/entities.rs::mobile_sprite_matches_the_paddle_hitbox_within_one_pixel"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
