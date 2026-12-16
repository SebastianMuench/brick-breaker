---
name: gortex-draw-draw-lava-lamp
description: "Work in the draw · draw · lava_lamp area — 22 symbols across 2 files (86% cohesion)"
---

# draw · draw · lava_lamp

22 symbols | 2 files | 86% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/lava_lamp.rs`
- `src/draw/pickups.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/lava_lamp.rs` | tint, time, height, center, draw_lamp, ... |
| `src/draw/pickups.rs` | kind, lit, center, size, mobile_size, ... |

## Connected Communities

- **draw · draw · arcade** (2 cross-edges)
- **power_ups · HeroEffects** (1 cross-edges)
- **draw +1 dirs · draw_game** (1 cross-edges)
- **draw +1 dirs · pulses_alternate_and_stop_after…** (1 cross-edges)

## How to Explore

```
analyze(operation:"communities", id:"community-11")
explore(operation:"context", task:"understand draw · draw · lava_lamp", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
