---
name: gortex-draw-shape
description: "Work in the draw · Shape area — 51 symbols across 1 files (84% cohesion)"
---

# draw · Shape

51 symbols | 1 files | 84% cohesion

## When to Use

Use this skill when working on files in:
- `src/draw/particles.rs`

## Key Files

| File | Symbols |
|------|---------|
| `src/draw/particles.rs` | Ring, pos, broken, celebrate, 0, ... |

## How to Explore

```
analyze(operation:"communities", id:"community-10")
explore(operation:"context", task:"understand draw · Shape", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
