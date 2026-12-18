# Player profiles and leaderboards

**Deferred.** Prioritize new power-ups, more levels and gameplay variety. Revisit this when people want to play another run and compare results with friends. Expect at most ten players.

## Player experience

- Keep guest play available without signing in, even if the leaderboard is offline.
- Let players choose a public nickname. Use a separate internal ID so renaming keeps their history.
- Give each player a private, randomly generated key to copy and save. Remember them in the browser with a secure HTTP-only session cookie. On another device or after clearing site data, they can paste the key to restore their profile. Anyone with the key can use the profile. Store only its hash on the server.
- Decide later whether anyone can create a profile or friends receive keys by invitation. For a small group, lost keys could be replaced manually.

## What counts as a run?

Count the first ball launch of a new game once. A restart counts when the next game launches. Extra lives, pauses, minigames and advancing to another level all belong to the same run.

Keep run totals on `Game` because `Game::start_level` replaces `World` in [game.rs](../src/game.rs). Create a run record on first launch and update the same record on `GameOver` or `GameWon` in `Game::apply_outcome`. Use a unique run ID so retries cannot double-count starts. Closing the tab leaves an unfinished run that still counts toward starts.

## Small first version

For the website, consider Vercel Functions and Neon Postgres. Check free plan terms and inactivity limits before committing to either. Keep database credentials on the server. Validate submissions and accept an honor system among friends.

- **Players** store the player ID, nickname, key hash and creation date.
- **Runs** store the run ID, player ID, start time, outcome, highest level, bricks destroyed and active playtime. Exclude pauses and menus from playtime.

Show personal history and monthly and all-time rankings for runs started, wins, highest level and fastest win. Keep individual runs so new rankings can use existing data. Consider a pub-style *Stammtisch* screen with bottle-cap medals.

Before adding high scores, define how points work and decide how to compare runs with different game speeds, item frequencies and enabled power-ups. Record the relevant settings if they affect eligibility.
