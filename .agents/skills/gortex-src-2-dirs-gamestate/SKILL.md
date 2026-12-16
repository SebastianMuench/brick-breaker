---
name: gortex-src-2-dirs-gamestate
description: "Work in the src +2 dirs · GameState area — 96 symbols across 11 files (77% cohesion)"
---

# src +2 dirs · GameState

96 symbols | 11 files | 77% cohesion

## When to Use

Use this skill when working on files in:
- `src/audio.rs`
- `src/draw/background.rs`
- `src/draw/ui.rs`
- `src/game.rs`
- `src/main.rs`
- `src/menu.rs`
- `src/screens/mod.rs`
- `src/screens/round.rs`
- `src/settings.rs`
- `src/state.rs`
- `src/world.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/audio.rs` | level, soundtrack_follows_level_and_result, level, state, settings, ... |
| `src/draw/background.rs` | shade |
| `src/draw/ui.rs` | set_ui_camera, draw_pause_button, pause_button |
| `src/game.rs` | update, action, state, Game, draw_playing, ... |
| `src/main.rs` | main |
| `src/menu.rs` | default, settings_menu, select_next, Restart, ALL, ... |
| `src/screens/mod.rs` | Show, 0, StartLevel, Fullscreen, Exit, ... |
| `src/screens/round.rs` | pause, ui, return_to_menu, pause_and_results_respect_selection_and_restart_level, selected, ... |
| `src/settings.rs` | seppong_fullscreen_state, sync_fullscreen |
| `src/state.rs` | GameOver, Minigame, 0, Settings, GameWon, ... |
| `src/world.rs` | resume_fraction |

## Connected Communities

- **src +4 dirs · advance** (6 cross-edges)
- **draw +1 dirs · Layout** (5 cross-edges)
- **draw +3 dirs** (4 cross-edges)
- **src · Audio** (2 cross-edges)
- **src +3 dirs** (2 cross-edges)
- **src +1 dirs · gallery** (1 cross-edges)
- **draw · draw · arcade** (1 cross-edges)
- **src +1 dirs · ticks_due** (1 cross-edges)
- **src +2 dirs · SettingOption** (1 cross-edges)
- **draw +1 dirs · GameTextures** (1 cross-edges)
- **draw · countdown_frame** (1 cross-edges)
- **src +4 dirs · GameEvent** (1 cross-edges)
- **src · toggles_filter_board_and_grill_…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-46")
explore(operation:"context", task:"understand src +2 dirs · GameState", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
