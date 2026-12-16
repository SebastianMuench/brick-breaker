# Repository Guidelines

## Project Structure & Module Organization

Seppong is a Rust 2024 Macroquad game for desktop and WebAssembly. In `src/`,
`main.rs` runs the game loop, `game.rs` coordinates updates and drawing, and
`state.rs` defines screen transitions. Entity types live in `entities.rs`,
movement and collisions in `system/`, and rendering in `draw/`. Runtime asset
paths are relative to the project root.

## Power-Ups and Minigames

See [Adding a power-up](README.md#adding-a-power-up) for the workflow.

- Register items in `src/power_ups/catalog.rs`. The catalog generates the
  `PowerUp` enum and drives pickup textures, dimensions, and gallery order.
  Keep the default weight of 1 unless deliberately changing balance. Weight
  controls which enabled item drops after the frequency check succeeds.
- Handle collection in `ActiveEffects::activate` in `src/power_ups/manager.rs`.
  Give complex effects their own module under `src/power_ups/`. Use the level
  clock (`timers.now`) or `effect_dt` for timed bonuses so they pause during
  minigames and scale with PartyBox slowdown. PartyBox waves and the ball's
  own slowdown countdown use the unscaled gameplay step (`STEP`).
- Share custom icon animations between falling items and gallery cards via
  `src/draw/pickups.rs`. Use the gallery's visible range for drawing and hit
  testing so the last page works with any number of items.
- Add challenges under `src/minigames/` and dispatch them through `Minigame`
  and the shared `GameState::Minigame` state. When several items land together,
  apply ordinary pickups in order and start only the first challenge.

## Language and Gallery Text

- German is the default. Use `GameSettings::language` and
  `lang.pick(german, english)` for player-facing text, including minigames,
  control hints and results. Check that pixel titles have glyphs for every
  letter in both languages in `src/draw/arcade.rs`.
- In `src/power_ups/catalog.rs`, supply `Localized(german, english)` for
  both the name and description. Name cards after the collectible shown in
  the artwork, such as Camel Balls. Describe what it does in the description.
  Keep brand names unchanged and translate common object names.
- Switch languages in Settings and check both languages for clipping on
  desktop and touch layouts.

## Gameplay Verification

Add focused tests for changed behavior, especially effect expiry, simultaneous
pickups, and round completion after a minigame reward. For UI changes, check
keyboard and pointer controls in landscape and portrait layouts. For gallery
changes, test navigation across pages and toggling a card on the last page.

- Add levels to both `LAYOUTS` and `PORTRAIT` in `src/levels.rs`. Check that
  required hits increase on each grid and only the final clear wins the game.
- For each El Dorado island, test a winning sequence of card and tile choices
  through `Challenge::travel` and verify that it reaches `Phase::Reveal`.

## WebAssembly Integration

For website updates, run `./scripts/sync-website.py` from the Seppong root.
It builds release WASM, copies changed game files and assets, updates both
cache keys and builds the website when files change. Use
`./scripts/sync-website.py --check` to check for drift without writing to
the website.

Keep browser imports in `web/index.html` and the website's
`../website/public/games/pong/index.html` compatible with the same WASM build.
The website has its own loader and fullscreen target. Preserve those when
porting changes. See `../website/AGENTS.md` for website updates.

## Build, Test, and Development Commands

- `cargo run`: builds and runs the desktop version locally.
- `cargo build`: checks that the default debug build compiles.
- `cargo build --release`: creates an optimized desktop build.
- `cargo test`: runs unit and integration tests when present.
- `cargo fmt`: formats Rust code with rustfmt.
- `cargo clippy --all-targets --all-features`: runs lint checks across targets.
- `rustup target add wasm32-unknown-unknown`: installs the WASM target if needed.
- `cargo build --target wasm32-unknown-unknown --release`: builds the game for WebAssembly.

## Coding Style & Naming Conventions

Use standard Rust formatting with 4-space indentation via `cargo fmt`. Keep modules focused and prefer explicit, descriptive names for gameplay concepts, such as `PowerUp`, `Game`, or `draw_pause`. Use `snake_case` for functions, variables, and modules. Use `PascalCase` for types and enum variants. Keep rendering in focused modules under `src/draw/` and expose shared entry points through `src/draw.rs`.

## Commit & Pull Request Guidelines

Git history uses conventional-style messages such as `feat(power-up): ...` and `fix(ball-velocity): ...`. Keep that pattern: `type(scope): short imperative summary`, with common types like `feat`, `fix`, `refactor`, and `test`.

Pull requests should include a concise description, linked issue if applicable, the commands run, and screenshots or a short recording for visual gameplay changes. Call out asset additions, balance changes, and any WASM-specific impact.

## Asset Generation Guidelines

All new game assets should use a pixel-art style consistent with the existing
`assets/` files, especially `assets/yachter.png`. Prefer crisp, readable
silhouettes, limited palettes, strong outlines, and deliberate blocky shading.
Avoid painterly, blurred, photorealistic, or high-detail rendered styles.

Export assets as PNG files with transparent backgrounds unless the game
specifically needs a solid background. Keep objects centered with minimal
empty padding, and name files in lowercase kebab-case, for example `speed-power-up.png` or `enemy-paddle.png`.

When requesting generated assets, describe the subject, orientation, scale,
palette, and gameplay purpose. Example: “pixel-art beer bottle paddle, side
view, amber glass, cream-and-gold label, transparent background, matching
`assets/yachter.png`.”

## Mobile Artwork and Previews

- Judge sprites at gameplay size in portrait and landscape. Use
  `assets/yachter-mobile.png` as a reference for contrast and simplified
  lettering. Preserve transparent margins that align artwork with hitboxes.
- The mobile paddle also supplies the menu bottle, outline and upright Beer
  Fountain bottle. Check the cap crop in `src/draw/fountain.rs` and run the
  sprite bounds test after changing the artwork.
- For visual comparisons, capture matching before and after screenshots.
  Open the comparison in Chromium for review when a desktop is available.
  This terminal cannot display inline image previews.

<!-- gortex:communities:start -->
## Community Skills

| Area | Description | Explore |
|------|-------------|---------|
| Audio 1 Dirs | 191 symbols | `analyze(operation:"communities", id:"community-0")` |
| Draw 3 Dirs | 174 symbols | `analyze(operation:"communities", id:"community-9")` |
| Src 4 Dirs Advance | 141 symbols | `analyze(operation:"communities", id:"community-25")` |
| Draw 1 Dirs Layout | 117 symbols | `analyze(operation:"communities", id:"community-8")` |
| Src 2 Dirs Gamestate | 96 symbols | `analyze(operation:"communities", id:"community-46")` |
| Src 4 Dirs Gameevent | 95 symbols | `analyze(operation:"communities", id:"community-16")` |
| System 2 Dirs Assert Approx Eq | 73 symbols | `analyze(operation:"communities", id:"community-49")` |
| Power Ups 2 Dirs | 70 symbols | `analyze(operation:"communities", id:"community-32")` |
| Src 3 Dirs | 60 symbols | `analyze(operation:"communities", id:"community-17")` |
| Power Ups 1 Dirs New | 59 symbols | `analyze(operation:"communities", id:"community-39")` |
| Draw Shape | 51 symbols | `analyze(operation:"communities", id:"community-10")` |
| Src 2 Dirs Settingoption | 47 symbols | `analyze(operation:"communities", id:"community-44")` |
| System 2 Dirs Paddle | 44 symbols | `analyze(operation:"communities", id:"community-14")` |
| Src 2 Dirs Advance | 37 symbols | `analyze(operation:"communities", id:"community-34")` |
| Draw 1 Dirs Travel | 37 symbols | `analyze(operation:"communities", id:"community-23")` |
| Draw 1 Dirs Gametextures | 29 symbols | `analyze(operation:"communities", id:"community-4")` |
| Draw Draw Arcade | 28 symbols | `analyze(operation:"communities", id:"community-12")` |
| Src 1 Dirs Ticks Due | 27 symbols | `analyze(operation:"communities", id:"community-52")` |
| Src 1 Dirs Advance | 26 symbols | `analyze(operation:"communities", id:"community-33")` |
| Draw 1 Dirs Draw Game | 23 symbols | `analyze(operation:"communities", id:"community-38")` |

<!-- gortex:communities:end -->
