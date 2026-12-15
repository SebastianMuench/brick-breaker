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
- [x] six progressively harder levels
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

Clear all six boards to win. Silver bricks take one hit, blue bricks take
two and gold bricks take three. The dots show how many hits a reinforced
brick has left. Fireballs break any brick immediately. Power-ups drop
only when a brick breaks.

Tap or press Space to advance after clearing a level. On Victory or Game
Over, use Up and Down to choose between playing again and the main menu.
Press Enter or Space to confirm, or Esc to return to the menu. A retry
starts the current level after a loss and level one after a win. Each board starts
with a fresh paddle and ball. Your item frequency setting carries over.

## Language

The game starts in German. Open **Einstellungen → Sprache** and tap the row
or press Left or Right to switch to English. The change applies immediately
and lasts until you close or reload the game.

## Item Overview

Tap or click a card to toggle its power-up. With a keyboard, use the arrows
to select a card and Space or Enter to toggle it. The gallery holds nine
cards per page. Use the on-screen arrows, Page Up or Page Down to switch
pages. Moving up or down across a page boundary also changes pages. Choices last until you
close or reload the game. Only enabled items drop, including during Grill.
Turning every item off stops drops. Leaving one on gives it every drop
at the usual item frequency.

## Adding a power-up

1. Add an entry to the catalog in `src/power_ups/catalog.rs`. The catalog
   generates the PowerUp enum and defines gallery order, text, pickup texture,
   hitbox size and placement. Give the collectible a name and describe its
   effect separately, both in German and English. Use `centered: true` for a centered drop.
   Weight 1 is standard. Relative weights only affect which enabled item drops
   after a brick passes the frequency check.
2. Handle the new variant in `ActiveEffects::activate` in
   `src/power_ups/manager.rs`. Keep complex behavior in its own module.
   Use the level clock or gameplay delta for timed effects so pauses and
   minigames preserve their duration.
3. Static icons work automatically. Add custom animation to the shared
   pickup renderer if needed. For a board game, return a Minigame from
   activation and add its update and drawing to `src/minigames/mod.rs`.
   The first minigame collected in a frame takes priority. Normal pickups
   still apply in collection order.

## El Dorado

Catch the golden mask to freeze play and visit one of eight islands.
Reach the temple at the top with four cards. Match machetes to jungle,
paddles to rivers and coins to deserts. Each step costs the number on the
neighboring tile. A strength-two card covers two consecutive one-cost
steps or one two-cost step.
Playing another card discards any leftover strength. Two weaker cards
cannot pay for a single step. Running out of moves ends the trip safely.

Tap a card and a highlighted tile, or use Left/Right for cards, Up/Down
for destinations and Enter or Space to move. At the temple, tap one of
three heroes or choose with Left/Right and confirm. For Nathan's Three
Wishes, tap bricks or use the arrows and confirm each target. The level
clock stays frozen until the last choice. Hero effects reset each level.

## Verräter an Bord!

Catch the game box to pause the round and reveal two pirates. One is secretly
the Meuterer. Tap a portrait or select with Left/Right and confirm with Enter
or Space. It's a 50/50 guess with no time limit or penalty for a wrong pick.

Find the mutineer and the Kraken smashes the fullest row, including reinforced
bricks. Ties go to the topmost row. Loot starts falling when play resumes.
Switch the box off in Item Overview to skip these encounters.

## JBL PartyBox 300

While a bass wave slows a free ball, other timed bonuses count down at
55% speed to match its movement. Multiple slow balls share the same
slowdown. Waves and falling items keep their normal pace.

## KENNER!

The cup takes over the paddle for six seconds. It chases reachable items,
tracks balls between pickups, releases sticky balls and bounces missed
balls back into play. The view clears for the last
second before control returns. Catch another cup to restart the effect.

## Beamer

Catch the bottle caps and let their violet projections pass through bricks.
Each projection deals one hit per contact, or breaks the brick immediately
with Fire Ball. Sticky Paddle hides a projection until release. Another
Beamer resets the 12-second timer. Pausing freezes the countdown.

## Pause menu

During a level, press P or Escape to pause or resume. Use Up and Down to
choose Resume, Restart Level, or Main Menu. Press Enter or Space to confirm.
Restart Level starts the current level over. Returning to the main menu ends
the run.

## Playing on a phone

Tap Play, then drag horizontally anywhere on the game canvas. In portrait
mode you can drag below the board to keep the paddle visible. Lift your
finger to release sticky balls. Tap the pause icon in the top right, then
tap a menu option. After a round, tap to continue.

Tap settings rows to cycle values or gallery cards to toggle items. Tap
Back to return to the main menu. Keyboard controls still work.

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
