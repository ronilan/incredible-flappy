//! DeadBird element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::dead_bird::{DeadBird, DeadBirdOptions};

fn cell(look: &Look, x: usize, y: usize) -> String {
    if y >= look.blocks().len() || x >= look.blocks()[y].len() {
        return String::new();
    }
    match look.blocks()[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_dead_bird() {
    init_tests();

    let bird = DeadBird::<()>::new(DeadBirdOptions {
        background: Some(16),
        dark: 16,
        light: 231,
        wing_background: 160,
        body_background: 220,
        belly_background: 214,
    });

    let look = flatten(&bird);
    assert_eq!(look.width(), 2);
    assert_eq!(look.height(), 5);
    assert!(!cell(&look, 0, 0).is_empty());
}