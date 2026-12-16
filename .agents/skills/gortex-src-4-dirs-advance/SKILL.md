---
name: gortex-src-4-dirs-advance
description: "Work in the src +4 dirs · advance area — 141 symbols across 14 files (70% cohesion)"
---

# src +4 dirs · advance

141 symbols | 14 files | 70% cohesion

## When to Use

Use this skill when working on files in:
- `src/audio.rs`
- `src/draw/particles.rs`
- `src/game.rs`
- `src/levels.rs`
- `src/minigames/expedition.rs`
- `src/minigames/mod.rs`
- `src/minigames/pirates.rs`
- `src/minigames/seppong.rs`
- `src/power_ups/manager.rs`
- `src/power_ups/spider_pig.rs`
- `src/screens/mod.rs`
- `src/screens/options.rs`
- `src/settings.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/audio.rs` | new, settings, timed_sounds_follow_their_own_clocks, zooms_lead_into_faster_loops_and_scratch_stops_the_music, seppong_audio_available |
| `src/draw/particles.rs` | Default |
| `src/game.rs` | new, textures, start_level, level |
| `src/levels.rs` | Standard, Landscape, Grid, Portrait |
| `src/minigames/expedition.rs` | Reveal, 0, Target, 0, Horizontal, ... |
| `src/minigames/mod.rs` | 0, FreeHit, Hero, ChallengeOutcome, columns, ... |
| `src/minigames/pirates.rs` | Kraken, fullest_row, advance, world, row, ... |
| `src/minigames/seppong.rs` | cabinet, dt, three_playable_layers_end_with_a_fake_zoom, ball, advance, ... |
| `src/power_ups/manager.rs` | kenner, entities, toast, grill_end_time, rainbow_mode_end_time, ... |
| `src/power_ups/spider_pig.rs` | web_clears_the_last_reinforced_brick_and_releases_its_drop |
| `src/screens/mod.rs` | settings |
| `src/screens/options.rs` | settings |
| `src/settings.rs` | drop_chance, enabled_items, effects_volume, speed, default, ... |
| `src/world.rs` | session, tick, input, entities, grid, ... |

## Entry Points

- `src/world.rs::sauna_follows_slowdown_pauses_and_stays_with_its_round`
- `src/audio.rs::timed_sounds_follow_their_own_clocks`
- `src/world.rs::partybox_stretches_bonuses_only_while_free_balls_are_slow`
- `src/minigames/seppong.rs::payout_damages_then_drops_once_and_resolves_round`
- `src/power_ups/spider_pig.rs::web_clears_the_last_reinforced_brick_and_releases_its_drop`

## Connected Communities

- **power_ups +2 dirs** (8 cross-edges)
- **power_ups +1 dirs · new** (6 cross-edges)
- **src +2 dirs · advance** (3 cross-edges)
- **draw +1 dirs · travel** (3 cross-edges)
- **src +1 dirs · ticks_due** (3 cross-edges)
- **src +4 dirs · GameEvent** (2 cross-edges)
- **src · RoundOutcome** (2 cross-edges)
- **power_ups · after_movement** (1 cross-edges)
- **src +2 dirs · GameState** (1 cross-edges)
- **src · toggles_filter_board_and_grill_…** (1 cross-edges)
- **power_ups +1 dirs · ignite** (1 cross-edges)
- **draw +3 dirs** (1 cross-edges)
- **system +2 dirs · Paddle** (1 cross-edges)
- **src · clamp_side_boundary_inside_world** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-25")
explore(operation:"context", task:"understand src +4 dirs · advance", format:"gcx")
relations(operation:"usages", target:{symbol:"src/world.rs::sauna_follows_slowdown_pauses_and_stays_with_its_round"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
