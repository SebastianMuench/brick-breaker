# Seppong

The goal of the project is to get familiar with Rust, so if you
find things you think could be improved, please let me know!
I'm always open to suggestions.

As I'm only at chapter 6 of the rust book, i'll refactor the
code as I learn more about it.

As I didn't want this to be too plain I've build-in some
references of my friend group.

## Future Plans

- [x] implement a power up that let's the beer bottle rotate and
      'shoot' a stream that pushes balls up
- [ ] rebalance power ups (either max amount or way lower drop chance) - this will be ongoing
- [ ] Nice Game Won/Lost Screens
- [ ] stylized background
- [x] handling the paddle height scaling
- [x] three progressively harder levels
- [x] multi-hit bricks
- [x] add a menu
- [ ] create background music
- [ ] improve bear fountain animation
- [ ] more power ups
  - [x] cowbell (Yachter toast that knocks balls upward)
  - [ ] fliesentisch (wichtig! not sure what this should do yet)
  - [x] Beamer (mirrored balls break bricks for 12 seconds)
  - [x] pool (rising water bounces balls back for eight seconds)
  - [x] JBL PartyBox 300 (alternating bass waves briefly slow balls on contact)
  - [ ] Mo power up (music skips and cycles between louder and quieter)

## Levels

Clear all three boards to win. Silver bricks take one hit, blue bricks take
two and gold bricks take three. The dots show how many hits a reinforced
brick has left. Fireballs break any brick immediately. Power-ups drop
only when a brick breaks.

Tap or press Space after each round to advance, retry the current board
after a loss, or replay from level one after winning. Each board starts
with a fresh paddle and ball. Your item frequency setting carries over.

## Beamer

Catch the bottle caps and let their violet projections pass through bricks.
Each projection deals one hit per contact, or breaks the brick immediately
with Fire Ball. Sticky Paddle hides a projection until release. Another
Beamer resets the 12-second timer. Pausing freezes the countdown.

## Playing on a phone

Tap Play, then drag horizontally anywhere on the game canvas. In portrait
mode you can drag below the board to keep the paddle visible. Lift your
finger to release sticky balls. Tap the pause icon in the top right, then
tap anywhere to resume. After a round, tap to continue.

Tap settings rows to cycle values or gallery cards to inspect items. Tap
the bottom hint to go back. Keyboard controls still work.

## Embedding the WebAssembly build

Build with `cargo build --target wasm32-unknown-unknown --release`.
Serve the following files together over HTTP, preserving the asset paths.

- `web/index.html` as `index.html`
- `target/wasm32-unknown-unknown/release/Seppong.wasm`
- The matching Macroquad `mq_js_bundle.js` from the website
- The entire `assets/` directory

The wrapper keeps touch gestures inside the canvas and resizes on rotation.
For a phone-sized iframe, allow room below the square board for dragging.
For example, add this after the desktop iframe styles in the parent page.

```css
@media (pointer: coarse) {
  .arcade iframe {
    width: 100vw;
    height: 76dvh;
  }

  .arcade-keys {
    display: none;
  }
}
```
