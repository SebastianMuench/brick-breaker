---
name: gortex-audio-1-dirs
description: "Work in the audio +1 dirs area — 191 symbols across 15 files (100% cohesion)"
---

# audio +1 dirs

191 symbols | 15 files | 100% cohesion

## When to Use

Use this skill when working on files in:
- `external-call::dep:scipy.io.wavfile.write`
- `external-call::dep:scipy.signal.butter`
- `external-call::dep:scipy.signal.sosfilt`
- `external-call::stdlib:numpy`
- `output/audio/after_dark.py`
- `output/audio/boogie.py`
- `output/audio/finish.py`
- `output/audio/fountain_fizz.py`
- `output/audio/last_drop.py`
- `output/audio/menu.py`
- `output/audio/parade.py`
- `output/audio/stone_break.py`
- `output/audio/stone_split.py`
- `output/audio/sunny.py`
- `output/audio/victory.py`

## Key Files

| File | Symbols |
|------|---------|
| `external-call::dep:scipy.io.wavfile.write` | scipy.io.wavfile.write |
| `external-call::dep:scipy.signal.butter` | scipy.signal.butter |
| `external-call::dep:scipy.signal.sosfilt` | scipy.signal.sosfilt |
| `external-call::stdlib:numpy` | numpy |
| `output/audio/after_dark.py` | n, s, clock, pitch, bass, ... |
| `output/audio/boogie.py` | beat, v, start, n, vol, ... |
| `output/audio/finish.py` | noise, hi, peak, render, clock, ... |
| `output/audio/fountain_fizz.py` | age, hi, s, noise, lo |
| `output/audio/last_drop.py` | place, pan, kind, note, s, ... |
| `output/audio/menu.py` | start, l, x, place, pitch, ... |
| `output/audio/parade.py` | d, s, n, pitch, bass, ... |
| `output/audio/stone_break.py` | burst, duration, level, start, lo, ... |
| `output/audio/stone_split.py` | hi, lo, duration, level, start, ... |
| `output/audio/sunny.py` | l, note, n, drum, vol, ... |
| `output/audio/victory.py` | note, pitch, n, s, drum, ... |

## How to Explore

```
analyze(operation:"communities", id:"community-0")
explore(operation:"context", task:"understand audio +1 dirs", format:"gcx")
```

_`format: "gcx"` returns the [GCX1 compact wire format](../../docs/wire-format.md) — round-trippable, ~27% fewer tokens than JSON. Drop it for JSON output; agents using `@gortex/wire` or the Go `github.com/gortexhq/gcx-go` package decode either._
