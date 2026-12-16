---
name: gortex-src-2-dirs-settingoption
description: "Work in the src +2 dirs · SettingOption area — 47 symbols across 3 files (80% cohesion)"
---

# src +2 dirs · SettingOption

47 symbols | 3 files | 80% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/options.rs`
- `src/screens/options.rs`
- `src/settings.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/options.rs` | SettingAction, Volume, 0, Speed, Next, ... |
| `src/screens/options.rs` | key, menu, tapped, keyboard_and_slider_volumes_are_independent_and_bounded, settings_respect_disabled_fullscreen_and_direct_speed_selection, ... |
| `src/settings.rs` | select_previous_value, Language, skip_disabled, option, dragging, ... |

## Entry Points

- `src/settings.rs::unavailable_fullscreen_stays_disabled_in_both_directions`
- `src/settings.rs::language_defaults_to_german_and_switches_both_ways`

## Connected Communities

- **draw +3 dirs** (6 cross-edges)
- **src +4 dirs · advance** (4 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-44")
explore(operation:"context", task:"understand src +2 dirs · SettingOption", format:"gcx")
relations(operation:"usages", target:{symbol:"src/settings.rs::unavailable_fullscreen_stays_disabled_in_both_directions"}, format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
