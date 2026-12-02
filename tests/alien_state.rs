//! Alien element state tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::alien::{Alien, AlienOptions, AlienKind};

#[test]
fn alien_step_vertical_non_roaming_stays_put() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: false,
        ..Default::default()
    });
    alien.y(10);
    alien.step_vertical(0, 20);
    assert_eq!(alien.get_y(), 10);
}

#[test]
fn alien_step_vertical_roaming_moves_down() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: true,
        ..Default::default()
    });
    alien.y(5);
    alien.step_vertical(0, 20);
    assert_eq!(alien.get_y(), 6);
}

#[test]
fn alien_step_vertical_bounces_at_top() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: true,
        ..Default::default()
    });
    alien.y(0);
    alien.step_vertical(0, 20);
    assert_eq!(alien.get_y(), 1);
}

#[test]
fn alien_step_vertical_bounces_at_bottom() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: true,
        ..Default::default()
    });
    alien.y(19);
    alien.step_vertical(0, 20);
    assert_eq!(alien.get_y(), 20);
}

#[test]
fn alien_marching_starts_stopped() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: false,
        ..Default::default()
    });
    assert!(!alien.marching());
}

#[test]
fn alien_start_stop_marching() {
    init_tests();

    let alien = Alien::<()>::new(AlienOptions {
        kind: AlienKind::Crab,
        roam: false,
        ..Default::default()
    });
    assert!(!alien.marching());
    alien.start_marching();
    assert!(alien.marching());
    alien.stop_marching();
    assert!(!alien.marching());
}

#[test]
fn alien_random_returns_classic_kind() {
    init_tests();

    let kind = AlienKind::random();
    assert!(
        matches!(kind, AlienKind::Crab | AlienKind::Squid | AlienKind::Octopus),
        "unexpected classic kind: {:?}",
        kind
    );
}

#[test]
fn alien_random_logo_returns_kitty_kind() {
    init_tests();

    let kind = AlienKind::random_logo();
    assert!(
        matches!(
            kind,
            AlienKind::Grok
                | AlienKind::Claude
                | AlienKind::Gemini
                | AlienKind::ChatGpt
        ),
        "unexpected logo kind: {:?}",
        kind
    );
}
