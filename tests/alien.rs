//! Alien element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::alien::{Alien, AlienOptions, AlienKind};

#[test]
fn alien_default_instantiates() {
    init_tests();

    let alien = Alien::<()>::default();
    assert_eq!(alien.get_handle(), "alien");
}

#[test]
fn alien_new_stores_kind_and_roam() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Squid,
        roam: false,
        ..Default::default()
    });
    assert_eq!(alien.get_handle(), "alien");
    assert_eq!(alien.options.kind, AlienKind::Squid);
    assert!(!alien.options.roam);
}

#[test]
fn alien_new_stores_crab_kind() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: true,
        ..Default::default()
    });
    assert_eq!(alien.options.kind, AlienKind::Crab);
    assert!(alien.options.roam);
}

#[test]
fn alien_default_kind_is_crab() {
    init_tests();

    let alien = Alien::<()>::default();
    assert_eq!(alien.options.kind, AlienKind::Crab);
    assert!(alien.options.roam);
}
