use super::{ChallengeOutcome, Reward};
use crate::{
    entities::PowerUp,
    power_ups::heroes::{Hero, targets},
    world::World,
};
use macroquad::rand;

pub const TEMPLE: usize = 1;
const START: usize = 17;

// Horizontal coordinates in half-hex widths, followed by row.
pub const CELLS: [(i8, i8); 19] = [
    (-2, 0),
    (0, 0),
    (2, 0),
    (-3, 1),
    (-1, 1),
    (1, 1),
    (3, 1),
    (-4, 2),
    (-2, 2),
    (0, 2),
    (2, 2),
    (4, 2),
    (-3, 3),
    (-1, 3),
    (1, 3),
    (3, 3),
    (-2, 4),
    (0, 4),
    (2, 4),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Jungle,
    River,
    Desert,
}
use Terrain::*;
pub type Card = (Terrain, u8);
const J: Card = (Jungle, 1);
const R: Card = (River, 1);
const D: Card = (Desert, 1);
const JJ: Card = (Jungle, 2);
const RR: Card = (River, 2);
const DD: Card = (Desert, 2);

struct Puzzle {
    tiles: [Card; 19],
    hand: [Card; 4],
}
#[rustfmt::skip]
const PUZZLES:&[Puzzle]=&[
 Puzzle{tiles:[
       RR,D,JJ,
     D,RR,JJ,R,
   R,J,DD,R,D,
     DD,J,D,JJ,
       R,J,RR
 ],hand:[JJ,RR,D,J]},
 Puzzle{tiles:[
       JJ,J,DD,
     D,DD,D,J,
   JJ,D,JJ,D,RR,
     R,J,RR,D,
       DD,J,R
 ],hand:[D,RR,JJ,J]},
 Puzzle{tiles:[
       RR,RR,J,
     D,JJ,J,DD,
   DD,R,D,J,RR,
     J,D,J,D,
       RR,J,DD
 ],hand:[R,JJ,DD,RR]},
 Puzzle{tiles:[
       D,JJ,R,
     JJ,D,RR,D,
   D,R,DD,J,JJ,
     JJ,R,D,RR,
       D,J,JJ
 ],hand:[JJ,R,D,RR]},
 Puzzle{tiles:[
       R,J,RR,
     J,J,R,D,
   JJ,RR,RR,D,RR,
     D,J,RR,RR,
       D,JJ,R
 ],hand:[J,DD,J,RR]},
 Puzzle{tiles:[
       DD,D,D,
     R,DD,JJ,D,
   RR,JJ,DD,D,DD,
     J,DD,JJ,R,
       R,R,R
 ],hand:[D,JJ,RR,D]},
 Puzzle{tiles:[
       D,DD,DD,
     R,JJ,DD,D,
   R,J,DD,D,RR,
     J,DD,DD,DD,
       J,DD,R
 ],hand:[RR,DD,JJ,D]},
 Puzzle{tiles:[
       D,R,R,
     R,JJ,JJ,J,
   RR,D,DD,JJ,DD,
     RR,D,D,DD,
       D,RR,D
 ],hand:[JJ,J,D,RR]},
];

#[derive(Clone, Copy)]
pub struct Trek {
    puzzle: usize,
    pub pos: usize,
    pub hand: [Card; 4],
    active: Option<usize>,
}
impl Trek {
    fn new(puzzle: usize) -> Self {
        Self {
            puzzle,
            pos: START,
            hand: PUZZLES[puzzle].hand,
            active: None,
        }
    }
    pub fn tile(self, i: usize) -> Card {
        PUZZLES[self.puzzle].tiles[i]
    }
    pub fn legal(self, card: usize, to: usize) -> bool {
        let (x, y) = CELLS[self.pos];
        let (u, v) = CELLS[to];
        let (kind, cost) = self.tile(to);
        let (tool, strength) = self.hand[card];
        matches!(((x - u).abs(), (y - v).abs()), (2, 0) | (1, 1))
            && kind == tool
            && strength >= cost
    }
    fn step(&mut self, card: usize, to: usize) {
        if !self.legal(card, to) {
            return;
        }
        if let Some(old) = self.active.replace(card)
            && old != card
        {
            self.hand[old].1 = 0;
        }
        self.hand[card].1 -= self.tile(to).1;
        self.pos = to;
    }
    fn playable(self) -> Option<usize> {
        (0..4).find(|&c| (0..19).any(|i| self.legal(c, i)))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Travel,
    Rules,
    Lost,
    Reveal,
    Chosen,
    Target,
}
#[derive(Clone, Copy)]
pub struct Challenge {
    pub trek: Trek,
    pub phase: Phase,
    pub age: f32,
    pub focus: usize,
    pub destination: Option<usize>,
    pub offer: [Hero; 3],
}
#[derive(Clone, Copy)]
pub enum Input {
    None,
    Rules,
    Horizontal(i32),
    Vertical(i32),
    Pick(usize),
    Move(usize),
    Confirm,
}

fn cycle(
    options: impl Iterator<Item = usize>,
    current: Option<usize>,
    delta: i32,
) -> Option<usize> {
    let list: Vec<_> = options.collect();
    if list.is_empty() {
        return None;
    }
    let i = list
        .iter()
        .position(|&x| Some(x) == current)
        .map_or(0, |i| {
            (i as i32 + delta).rem_euclid(list.len() as i32) as usize
        });
    Some(list[i])
}

impl Challenge {
    pub fn new() -> Self {
        let trek = Trek::new(rand::gen_range(0, PUZZLES.len()));
        Self {
            trek,
            phase: Phase::Travel,
            age: 0.,
            focus: trek.playable().unwrap(),
            destination: None,
            offer: [Hero::Lara; 3],
        }
    }
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.age = 0.;
    }
    pub fn selected_tile(&self) -> Option<usize> {
        self.destination
            .or_else(|| (0..19).find(|&i| self.trek.legal(self.focus, i)))
    }
    fn travel(&mut self, input: Input, items: &[crate::entities::PowerUp]) {
        if self.phase == Phase::Rules {
            if matches!(input, Input::Rules | Input::Confirm) {
                self.enter(Phase::Travel);
            }
            return;
        }
        let mut focus = self.focus;
        let to = match input {
            Input::Horizontal(d) => {
                focus = cycle((0..4).filter(|&i| self.trek.hand[i].1 > 0), Some(focus), d).unwrap();
                None
            }
            Input::Pick(i) => {
                if self.trek.hand[i].1 > 0 {
                    focus = i;
                }
                None
            }
            Input::Vertical(d) => {
                self.destination = cycle(
                    (0..19).filter(|&i| self.trek.legal(focus, i)),
                    self.selected_tile(),
                    d,
                );
                return;
            }
            Input::Move(i) => Some(i),
            Input::Confirm => self.selected_tile(),
            Input::Rules => {
                self.enter(Phase::Rules);
                return;
            }
            Input::None => return,
        };
        self.focus = focus;
        self.destination = None;
        if let Some(i) = to
            && self.trek.legal(focus, i)
        {
            self.trek.step(focus, i);
            if i == TEMPLE {
                self.offer = Hero::offer(items);
                self.focus = 0;
                self.enter(Phase::Reveal);
            } else if let Some(next) = self.trek.playable() {
                if !(0..19).any(|i| self.trek.legal(focus, i)) {
                    self.focus = next;
                }
            } else {
                self.enter(Phase::Lost);
            }
        }
    }

    pub fn advance(
        &mut self,
        world: &mut World,
        enabled_items: &[PowerUp],
        input: Input,
        dt: f32,
    ) -> ChallengeOutcome {
        self.age += dt;
        match self.phase {
            Phase::Travel | Phase::Rules => self.travel(input, enabled_items),
            Phase::Lost if self.age >= 1.2 => return ChallengeOutcome::Lost,
            Phase::Reveal if self.age >= 0.65 => match input {
                Input::Horizontal(d) => self.focus = (self.focus as i32 + d).rem_euclid(3) as usize,
                Input::Pick(_) | Input::Confirm => {
                    if let Input::Pick(i) = input {
                        self.focus = i;
                    }
                    self.enter(Phase::Chosen);
                }
                _ => {}
            },
            Phase::Chosen if self.age >= 0.85 => {
                let hero = self.offer[self.focus];
                world.apply_reward(Reward::Hero(hero));
                if hero != Hero::Nathan {
                    return ChallengeOutcome::Won;
                }
                self.focus = targets(&world.entities).next().unwrap();
                self.enter(Phase::Target);
            }
            Phase::Target => {
                let e = &world.entities;
                match input {
                    Input::Horizontal(d) => {
                        self.focus = cycle(targets(e), Some(self.focus), d).unwrap()
                    }
                    Input::Vertical(d) => {
                        let w = crate::BLOCKS_W;
                        let mut order: Vec<_> = targets(e).collect();
                        order.sort_by_key(|i| (i % w, i / w));
                        self.focus = cycle(order.into_iter(), Some(self.focus), d).unwrap();
                    }
                    Input::Pick(_) | Input::Confirm => {
                        world.apply_reward(Reward::Wish(if let Input::Pick(i) = input {
                            i
                        } else {
                            self.focus
                        }));
                        let e = &world.entities;
                        if e.heroes.wishes == 0 {
                            return ChallengeOutcome::Won;
                        }
                        self.focus = targets(e)
                            .find(|&i| i >= self.focus)
                            .or_else(|| targets(e).next())
                            .unwrap();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        ChallengeOutcome::Running
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wishes_keep_play_frozen_until_the_last_target() {
        let settings = crate::settings::GameSettings::default();
        let mut world = World::new(0, crate::levels::Grid::Standard, &settings);
        let mut challenge = Challenge::new();
        challenge.offer = [Hero::Nathan; 3];
        challenge.focus = 0;
        challenge.enter(Phase::Chosen);
        for expected in [3, 2, 1, 0] {
            let result = challenge.advance(&mut world, &[], Input::Confirm, 1.);
            assert_eq!(world.entities.heroes.wishes, expected);
            assert_eq!(
                result,
                if expected == 0 {
                    ChallengeOutcome::Won
                } else {
                    ChallengeOutcome::Running
                }
            );
            assert_eq!(world.timers.now, 0.);
        }
    }

    fn winning_route(t: Trek) -> Option<Vec<(usize, usize)>> {
        if t.pos == TEMPLE {
            return Some(Vec::new());
        }
        for card in 0..4 {
            for tile in 0..CELLS.len() {
                if !t.legal(card, tile) {
                    continue;
                }
                let mut next = t;
                next.step(card, tile);
                if let Some(mut route) = winning_route(next) {
                    route.push((card, tile));
                    return Some(route);
                }
            }
        }
        None
    }

    #[test]
    fn rules_preserve_the_current_move_without_spending_points() {
        let mut c = Challenge::new();
        c.trek = Trek::new(0);
        c.travel(Input::Pick(0), &[]);
        c.travel(Input::Move(13), &[]);
        c.destination = Some(8);
        let hand = c.trek.hand;
        c.travel(Input::Rules, &[]);
        assert!(c.phase == Phase::Rules);
        c.travel(Input::Horizontal(1), &[]);
        c.travel(Input::Move(8), &[]);
        c.travel(Input::Confirm, &[]);
        assert!(c.phase == Phase::Travel);
        assert_eq!(c.trek.pos, 13);
        assert_eq!(c.trek.hand, hand);
        assert_eq!(c.trek.active, Some(0));
        assert_eq!(c.focus, 0);
        assert_eq!(c.destination, Some(8));
    }

    #[test]
    fn every_island_has_a_route() {
        for i in 0..PUZZLES.len() {
            let mut challenge = Challenge::new();
            challenge.trek = Trek::new(i);
            let route = winning_route(challenge.trek).unwrap_or_else(|| panic!("island {i}"));
            for (card, tile) in route.into_iter().rev() {
                challenge.travel(Input::Pick(card), &[]);
                challenge.travel(Input::Move(tile), &[]);
            }
            assert!(challenge.phase == Phase::Reveal, "island {i}");
        }
    }
    #[test]
    fn new_routes_reach_the_hero_offer_after_spending_all_four_cards() {
        let routes: &[&[(usize, usize)]] = &[
            &[(1, 16), (1, 12), (3, 8), (0, 4), (2, 1)],
            &[(2, 18), (2, 15), (0, 10), (1, 5), (3, 1)],
            &[(2, 16), (2, 12), (0, 7), (0, 3), (3, 0), (1, 1)],
            &[(2, 14), (0, 10), (1, 6), (3, 2), (3, 1)],
        ];
        for (island, route) in (4..).zip(routes) {
            let mut challenge = Challenge::new();
            challenge.trek = Trek::new(island);
            for &(card, tile) in *route {
                challenge.travel(Input::Pick(card), &[]);
                challenge.travel(Input::Move(tile), &[]);
                assert_eq!(challenge.trek.pos, tile, "island {island}");
            }
            assert!(challenge.phase == Phase::Reveal);
            assert!(challenge.trek.hand.iter().all(|card| card.1 == 0));
        }
    }

    #[test]
    fn dead_end_closes_the_expedition_without_a_reveal() {
        let mut c = Challenge::new();
        c.trek = Trek::new(0);
        for (card, tile) in [(1, 16), (3, 17), (2, 14), (0, 17), (0, 13)] {
            c.travel(Input::Pick(card), &[]);
            c.travel(Input::Move(tile), &[]);
            assert_eq!(c.trek.pos, tile);
        }
        assert!(c.phase == Phase::Lost);
        let mut world = World::new(0, crate::levels::Grid::Standard, &Default::default());
        let outcome = c.advance(&mut world, &[], Input::None, 1.2);
        assert_eq!(outcome, ChallengeOutcome::Lost);
        assert!(matches!(
            world.resolve_minigame(crate::minigames::Minigame::Expedition(c), outcome),
            crate::world::RoundOutcome::Playing
        ));
        assert!(matches!(
            world.entities.events.as_slice(),
            [crate::events::GameEvent::MinigameLost]
        ));
    }
    #[test]
    fn match_adjacent_cost_and_discard_unused_strength() {
        let mut t = Trek::new(0);
        assert!(!t.legal(0, 8));
        assert!(!t.legal(1, 13));
        t.step(0, 13);
        assert_eq!(t.hand[0], J);
        assert!(t.legal(0, 8));
        t.hand = [J, R, D, D];
        assert!(!t.legal(2, 9) && !t.legal(3, 9));
        t.step(2, 14);
        assert_eq!(t.hand[0].1, 0);
        assert!(!t.legal(0, 13));
    }
}
