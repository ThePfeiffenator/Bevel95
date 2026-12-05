//! Hearts' Help books. The navigation follows each Windows' own book: Windows 95's MSHEARTS.HLP
//! with its contents file (The object of Hearts, Playing Hearts, Strategy and tips), Windows 98's
//! MSHEARTS.CHM (a welcome page, then The object of Hearts, Playing Hearts, Scoring Hearts,
//! Strategies and tips, and its four index words). The instructions are written for Bevel95.

use crate::help::{Catalog, Entry, EntryIcon, Keyword, Style, Topic};
use crate::theme::Era;
use Style::{Body, Bullet, Link, Note, Step, Subhead, Title};

const OBJECT: usize = 0;
const PLAY: usize = 1;
const STRATEGY: usize = 2;
const SCORE: usize = 3;

fn page(label: &str, topic: usize) -> Entry {
    Entry { label: label.into(), depth: 0, topic: Some(topic), icon: EntryIcon::Page }
}

fn object(era: Era, title: &str) -> Topic {
    Topic::from_paragraphs(
        title,
        &[
            (if era == Era::Win95 { Title } else { Subhead }, title),
            (
                Body,
                "Hearts is played by four people with all 52 cards. The aim is to end with as few points as possible.",
            ),
            (
                Body,
                "Each heart you take counts one point, and the queen of spades counts thirteen. The game ends when someone reaches 100 points; the player with the fewest points wins.",
            ),
        ],
    )
}

fn play(era: Era, title: &str) -> Topic {
    Topic::from_paragraphs(
        title,
        &[
            (if era == Era::Win95 { Title } else { Subhead }, title),
            (
                Step(1),
                "Click three cards to pass, then click the Pass button. You pass to the left in the first hand, to the right in the second, across in the third, and keep your cards in the fourth.",
            ),
            (Step(2), "Click OK to take the three cards passed to you."),
            (
                Step(3),
                "The player with the two of clubs leads it. Click a card to play it; each player must follow the suit led if possible.",
            ),
            (Step(4), "The highest card of the suit led takes the trick, and its taker leads next."),
            (if era == Era::Win95 { Subhead } else { Note }, "Notes"),
            (Bullet, "No hearts or queen of spades can be played on the first trick."),
            (
                Bullet,
                "Hearts cannot be led until a heart has been played on an earlier trick, unless you have nothing else.",
            ),
            (
                Bullet,
                "To see the scores, choose Score from the Game menu. To change the computer players' names or how fast the cards move, choose Options.",
            ),
        ],
    )
}

fn strategy(era: Era, title: &str) -> Topic {
    Topic::from_paragraphs(
        title,
        &[
            (if era == Era::Win95 { Title } else { Subhead }, title),
            (
                Bullet,
                "Pass the queen of spades, and the ace and king of spades, unless you hold many spades to protect them.",
            ),
            (Bullet, "Passing all your cards of a short suit lets you discard points when that suit is led."),
            (Bullet, "Play the highest card that will not take the trick."),
            (
                Bullet,
                "If you take every heart and the queen of spades, you shoot the moon: you score nothing and every other player scores 26.",
            ),
        ],
    )
}

fn score(title: &str) -> Topic {
    Topic::from_paragraphs(
        title,
        &[
            (Subhead, title),
            (
                Body,
                "At the end of each hand the points you took are added to your score: one for each heart, thirteen for the queen of spades.",
            ),
            (Body, "The score sheet lists everyone's running total after each hand. The leaders are shown in blue."),
        ],
    )
}

fn index(rows: &[(&str, usize)]) -> Vec<Keyword> {
    rows.iter().map(|&(label, topic)| Keyword { label: label.into(), topic }).collect()
}

pub fn catalog(era: Era) -> Catalog {
    if era == Era::Win95 {
        return Catalog {
            title: "Hearts  Help".into(),
            home: OBJECT,
            topics: vec![
                object(era, "The object of Hearts"),
                play(era, "Playing Hearts"),
                strategy(era, "Strategy and tips"),
            ],
            contents: vec![
                page("The object of Hearts", OBJECT),
                page("Playing Hearts", PLAY),
                page("Strategy and tips", STRATEGY),
            ],
            index: index(&[("object of the game", OBJECT), ("playing the game", PLAY), ("strategy", STRATEGY)]),
        };
    }
    const WELCOME: usize = 4;
    let mut welcome = Topic::from_paragraphs(
        "Welcome to Help",
        &[
            (Title, "Welcome to Help"),
            (Body, "Use this book to learn how to play Hearts."),
            (Bullet, "Browse the contents to get started."),
            (Bullet, "Look up a word in the index."),
            (Link(OBJECT), "The object of Hearts"),
        ],
    );
    welcome.welcome = true;
    Catalog {
        title: "Hearts Help".into(),
        home: WELCOME,
        topics: vec![
            object(era, "The object of Hearts"),
            play(era, "To play Hearts"),
            strategy(era, "Strategies and tips"),
            score("To score Hearts"),
            welcome,
        ],
        contents: vec![
            page("The object of Hearts", OBJECT),
            page("Playing Hearts", PLAY),
            page("Scoring Hearts", SCORE),
            page("Strategies and tips", STRATEGY),
        ],
        index: index(&[
            ("object of the game", OBJECT),
            ("playing the game", PLAY),
            ("scoring", SCORE),
            ("strategies and tips", STRATEGY),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_book_has_its_own_contents() {
        assert_eq!(catalog(Era::Win95).contents.len(), 3);
        let w98 = catalog(Era::Win98);
        assert_eq!(w98.contents.len(), 4);
        assert_eq!(w98.topics[w98.home].title, "Welcome to Help");
        assert!(w98.index.iter().all(|k| k.topic < w98.topics.len()));
    }
}
