//! Bevel95's own computer players: ordinary, sound Hearts play written from the rules of the game
//! (not taken from the original program; private/decisions.md, "Hearts"). They pass their most
//! dangerous cards, duck under the card that is winning a trick, get rid of the queen of spades
//! and high hearts when they cannot follow suit, flush the queen with low spades, and try to take
//! a point themselves when one player is plainly shooting the moon. Given the same cards they
//! always choose the same.

use super::game::{Card, PLAYERS, Trick, legal};
use crate::solitaire::game::Suit;

/// What a player knows when it is its turn.
#[derive(Clone, Debug)]
pub struct View<'a> {
    pub seat: usize,
    pub hand: &'a [Card],
    pub trick: &'a Trick,
    /// The hand's first trick.
    pub first: bool,
    pub broken: bool,
    /// Every card already played this hand, in earlier tricks.
    pub played: &'a [Card],
    /// The points each seat has taken so far this hand.
    pub taken: [i32; PLAYERS],
}

fn count(hand: &[Card], suit: Suit) -> usize {
    hand.iter().filter(|c| c.suit == suit).count()
}

/// How badly `card` should leave the hand before play starts.
fn pass_danger(card: Card, hand: &[Card]) -> i32 {
    let spades = count(hand, Suit::Spades);
    let holds_queen = hand.contains(&Card::QUEEN_OF_SPADES);
    let r = i32::from(card.rank);
    match card.suit {
        Suit::Spades if card == Card::QUEEN_OF_SPADES => {
            // The queen is safe behind four or more other spades.
            if spades >= 5 { 5 } else { 100 }
        }
        Suit::Spades if card.rank > 12 => {
            // The ace and king catch the queen unless enough spades guard them.
            if holds_queen && spades >= 5 || spades >= 6 { 8 } else { 80 + r }
        }
        Suit::Spades => r - 10,
        Suit::Hearts => 3 * r - 6,
        _ => {
            // Emptying a short suit makes a void to throw points into.
            let short = count(hand, card.suit) <= 3;
            r * 2 + if short { 8 } else { 0 } - if card == Card::TWO_OF_CLUBS { 40 } else { 0 }
        }
    }
}

/// The three cards a player passes.
pub fn choose_pass(hand: &[Card]) -> [Card; 3] {
    let mut by_danger: Vec<Card> = hand.to_vec();
    by_danger.sort_by_key(|&c| (-pass_danger(c, hand), std::cmp::Reverse(c.rank), c.sort_key()));
    [by_danger[0], by_danger[1], by_danger[2]]
}

/// A player is plainly shooting the moon: it has taken every point given so far, and enough of
/// them that the rest are within reach.
fn shooter(view: &View) -> Option<usize> {
    let total: i32 = view.taken.iter().sum();
    let s = (0..PLAYERS).find(|&s| view.taken[s] > 0 && view.taken[s] == total)?;
    (s != view.seat && total >= 14).then_some(s)
}

/// The card currently taking the trick, and whose it is.
fn winning(trick: &Trick) -> Option<(usize, Card)> {
    let seat = trick.winner()?;
    trick.cards[seat].map(|c| (seat, c))
}

fn lowest(cards: &[Card]) -> Card {
    *cards.iter().min_by_key(|c| (c.rank, c.sort_key())).unwrap()
}

fn highest(cards: &[Card]) -> Card {
    *cards.iter().max_by_key(|c| (c.rank, c.sort_key())).unwrap()
}

/// The card to throw away when the suit led cannot be followed (or on a lead, the worst card).
fn discard(choices: &[Card], view: &View) -> Card {
    let queen_out = !view.played.contains(&Card::QUEEN_OF_SPADES);
    let danger = |c: Card| -> i32 {
        let r = i32::from(c.rank);
        if c == Card::QUEEN_OF_SPADES {
            200
        } else if c.suit == Suit::Spades && c.rank > 12 && queen_out && !view.hand.contains(&Card::QUEEN_OF_SPADES) {
            150 + r
        } else if c.suit == Suit::Hearts {
            100 + r
        } else {
            // High cards of short suits first: they would take tricks later.
            r * 3 - count(view.hand, c.suit) as i32
        }
    };
    *choices.iter().max_by_key(|&&c| (danger(c), c.sort_key())).unwrap()
}

/// The card a computer player plays.
pub fn choose_play(view: &View) -> Card {
    let choices = legal(view.hand, view.trick, view.first, view.broken);
    debug_assert!(!choices.is_empty());
    if choices.len() == 1 {
        return choices[0];
    }
    let shooter = shooter(view);
    match view.trick.led() {
        None => lead(&choices, view, shooter),
        Some(led) => {
            let following = choices.iter().any(|c| c.suit == led);
            if following { follow(&choices, view, led, shooter) } else { discard(&choices, view) }
        }
    }
}

fn lead(choices: &[Card], view: &View, shooter: Option<usize>) -> Card {
    let queen_out = !view.played.contains(&Card::QUEEN_OF_SPADES) && !view.hand.contains(&Card::QUEEN_OF_SPADES);
    // Stopping a moon shot: lead a high heart to take a point back.
    if shooter.is_some() {
        let hearts: Vec<Card> = choices.iter().copied().filter(|c| c.suit == Suit::Hearts).collect();
        if !hearts.is_empty() {
            return highest(&hearts);
        }
    }
    // Flush the queen with a low spade when the ace, king and queen are all elsewhere.
    let spades: Vec<Card> = choices.iter().copied().filter(|c| c.suit == Suit::Spades && c.rank < 12).collect();
    let high_spades = view.hand.iter().any(|c| c.suit == Suit::Spades && c.rank >= 12);
    if queen_out && !high_spades && !spades.is_empty() {
        return lowest(&spades);
    }
    // Otherwise the lowest card of the suit whose lowest card is lowest, keeping the queen and
    // the spades above it back while the queen is out.
    let safe: Vec<Card> = choices
        .iter()
        .copied()
        .filter(|c| !(c.suit == Suit::Spades && c.rank >= 12) || !queen_out && *c != Card::QUEEN_OF_SPADES)
        .filter(|&c| c != Card::QUEEN_OF_SPADES)
        .collect();
    let pool = if safe.is_empty() { choices } else { &safe[..] };
    *pool.iter().min_by_key(|c| (c.rank, count(view.hand, c.suit), c.sort_key())).unwrap()
}

fn follow(choices: &[Card], view: &View, led: Suit, shooter: Option<usize>) -> Card {
    let suit: Vec<Card> = choices.iter().copied().filter(|c| c.suit == led).collect();
    let (winner, top) = winning(view.trick).expect("a led trick has a winner");
    let last = view.trick.count() == PLAYERS - 1;
    let points = view.trick.points();
    let below: Vec<Card> = suit.iter().copied().filter(|c| c.rank < top.rank).collect();
    let queen_out = !view.played.contains(&Card::QUEEN_OF_SPADES);
    // Stop a moon shot: take a trick with points from the shooter when possible.
    if let Some(s) = shooter
        && winner == s
        && points > 0
        && suit.iter().any(|c| c.rank > top.rank)
    {
        return highest(&suit);
    }
    // Spades: throw the queen under the ace or king, never play the ace or king while the queen
    // may still fall on it.
    if led == Suit::Spades {
        if suit.contains(&Card::QUEEN_OF_SPADES) && top.rank > 12 {
            return Card::QUEEN_OF_SPADES;
        }
        let without_queen: Vec<Card> = suit.iter().copied().filter(|&c| c != Card::QUEEN_OF_SPADES).collect();
        if !below.is_empty() {
            let duck: Vec<Card> = below.iter().copied().filter(|&c| c != Card::QUEEN_OF_SPADES).collect();
            if !duck.is_empty() {
                return highest(&duck);
            }
        }
        if last && points == 0 && !without_queen.is_empty() {
            return highest(&without_queen);
        }
        let safe: Vec<Card> = without_queen.iter().copied().filter(|c| !(queen_out && c.rank > 12)).collect();
        return if !safe.is_empty() {
            lowest(&safe)
        } else if !without_queen.is_empty() {
            lowest(&without_queen)
        } else {
            lowest(&suit)
        };
    }
    // Duck: the highest card that still loses.
    if !below.is_empty() {
        return highest(&below);
    }
    // Must take it: last to play with nothing to lose takes it with the highest; otherwise the
    // lowest (another player may still go higher).
    if last && points == 0 {
        // Never the first trick's last card when it could cost nothing either way.
        return highest(&suit);
    }
    lowest(&suit)
}

#[cfg(test)]
mod tests {
    use super::super::game::{self, HAND, Random, hand_score};
    use super::*;

    fn c(s: Suit, r: u8) -> Card {
        Card::new(s, r)
    }

    /// Plays whole games between four computer players: every card legal, every hand 26 points.
    #[test]
    fn computer_players_play_whole_games_with_legal_cards() {
        for seed in 0..40u64 {
            let mut random = Random::new(seed);
            let mut totals = [0; PLAYERS];
            let mut hand_no = 0;
            while totals.iter().all(|&t| t < game::GAME_OVER_AT) {
                let mut hands = game::deal(&mut random);
                let pass = game::Pass::for_hand(hand_no);
                if pass != game::Pass::Keep {
                    let chosen: Vec<[Card; 3]> = hands.iter().map(|h| choose_pass(h)).collect();
                    for (from, cards) in chosen.iter().enumerate() {
                        for card in cards {
                            hands[from].retain(|x| x != card);
                        }
                    }
                    for (from, cards) in chosen.iter().enumerate() {
                        hands[pass.to(from)].extend_from_slice(cards);
                    }
                }
                let mut leader = (0..PLAYERS).find(|&s| hands[s].contains(&Card::TWO_OF_CLUBS)).unwrap();
                let (mut played, mut taken, mut broken) = (Vec::new(), [0; PLAYERS], false);
                for t in 0..HAND {
                    let mut trick = Trick::new(leader);
                    while !trick.full() {
                        let seat = trick.next();
                        let view = View {
                            seat,
                            hand: &hands[seat],
                            trick: &trick,
                            first: t == 0,
                            broken,
                            played: &played,
                            taken,
                        };
                        let card = choose_play(&view);
                        assert!(
                            game::check(card, &hands[seat], &trick, t == 0, broken).is_ok(),
                            "seed {seed}: {card:?}"
                        );
                        hands[seat].retain(|&x| x != card);
                        broken |= card.suit == Suit::Hearts;
                        trick.cards[seat] = Some(card);
                    }
                    leader = trick.winner().unwrap();
                    taken[leader] += trick.points();
                    played.extend(trick.cards.iter().flatten());
                }
                assert_eq!(taken.iter().sum::<i32>(), 26);
                let score = hand_score(taken);
                for s in 0..PLAYERS {
                    totals[s] += score[s];
                }
                hand_no += 1;
                assert!(hand_no < 60, "seed {seed}: the game ends");
            }
        }
    }

    #[test]
    fn a_short_queen_and_high_hearts_are_passed() {
        let hand = [
            c(Suit::Clubs, 2),
            c(Suit::Clubs, 7),
            c(Suit::Clubs, 9),
            c(Suit::Diamonds, 3),
            c(Suit::Diamonds, 4),
            c(Suit::Diamonds, 8),
            c(Suit::Diamonds, 10),
            c(Suit::Spades, 3),
            Card::QUEEN_OF_SPADES,
            c(Suit::Hearts, 4),
            c(Suit::Hearts, 9),
            c(Suit::Hearts, 13),
            c(Suit::Hearts, 14),
        ];
        let pass = choose_pass(&hand);
        assert!(pass.contains(&Card::QUEEN_OF_SPADES));
        assert!(pass.contains(&c(Suit::Hearts, 14)));
        assert!(pass.contains(&c(Suit::Hearts, 13)));
    }

    #[test]
    fn the_queen_goes_under_the_ace_and_a_void_throws_her_away() {
        let hand = [Card::QUEEN_OF_SPADES, c(Suit::Spades, 4), c(Suit::Hearts, 9)];
        let mut trick = Trick::new(1);
        trick.cards[1] = Some(c(Suit::Spades, 14));
        let view = View { seat: 2, hand: &hand, trick: &trick, first: false, broken: true, played: &[], taken: [0; 4] };
        assert_eq!(choose_play(&view), Card::QUEEN_OF_SPADES);
        let void = [Card::QUEEN_OF_SPADES, c(Suit::Hearts, 9), c(Suit::Diamonds, 13)];
        let mut clubs = Trick::new(1);
        clubs.cards[1] = Some(c(Suit::Clubs, 6));
        let view =
            View { seat: 2, hand: &void, trick: &clubs, first: false, broken: false, played: &[], taken: [0; 4] };
        assert_eq!(choose_play(&view), Card::QUEEN_OF_SPADES);
    }

    #[test]
    fn a_player_ducks_and_the_last_player_takes_a_clean_trick_high() {
        let hand = [c(Suit::Diamonds, 5), c(Suit::Diamonds, 9), c(Suit::Diamonds, 13)];
        let mut trick = Trick::new(0);
        trick.cards[0] = Some(c(Suit::Diamonds, 10));
        let view =
            View { seat: 1, hand: &hand, trick: &trick, first: false, broken: false, played: &[], taken: [0; 4] };
        assert_eq!(choose_play(&view), c(Suit::Diamonds, 9), "the highest that still loses");
        let high = [c(Suit::Diamonds, 11), c(Suit::Diamonds, 13)];
        let mut full = Trick::new(0);
        full.cards[0] = Some(c(Suit::Diamonds, 3));
        full.cards[1] = Some(c(Suit::Diamonds, 4));
        full.cards[2] = Some(c(Suit::Diamonds, 6));
        let view = View { seat: 3, hand: &high, trick: &full, first: false, broken: false, played: &[], taken: [0; 4] };
        assert_eq!(choose_play(&view), c(Suit::Diamonds, 13));
    }

    #[test]
    fn a_plain_moon_shot_is_stopped_with_a_heart() {
        let hand = [c(Suit::Hearts, 14), c(Suit::Hearts, 2), c(Suit::Clubs, 3)];
        let trick = Trick::new(2);
        let view =
            View { seat: 2, hand: &hand, trick: &trick, first: false, broken: true, played: &[], taken: [0, 18, 0, 0] };
        assert_eq!(choose_play(&view), c(Suit::Hearts, 14));
    }
}
