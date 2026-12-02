//! Alien element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::alien::{Alien, AlienOptions, AlienKind};

fn cell(look: &Look, x: usize, y: usize) -> String {
    match look.blocks()[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_alien_crab_default() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: false,
        color: 9,
        image: None,
    });

    let look = flatten(&alien);
    assert_eq!(look.width(), 6);
    assert_eq!(look.height(), 4);
    // Crab frame A should have content at specific positions
    assert!(!cell(&look, 2, 0).is_empty()); // "X" at (2,0)
    assert!(!cell(&look, 5, 0).is_empty()); // "X" at (5,0)
    assert!(!cell(&look, 1, 2).is_empty()); // "X" at (1,2)
}

#[test]
fn visual_alien_squid() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Squid,
        roam: false,
        color: 11,
        image: None,
    });

    let look = flatten(&alien);
    assert_eq!(look.width(), 4);
    assert_eq!(look.height(), 4);
    assert!(!cell(&look, 3, 0).is_empty()); // "X" at (3,0)
}

#[test]
fn visual_alien_octopus() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Octopus,
        roam: false,
        color: 12,
        image: None,
    });

    let look = flatten(&alien);
    assert_eq!(look.width(), 6);
    assert_eq!(look.height(), 4);
}