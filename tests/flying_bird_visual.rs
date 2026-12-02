//! FlyingBird element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::flying_bird::{FlyingBird, FlyingBirdOptions};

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
fn visual_flying_bird_with_colors() {
    init_tests();

    let bird = FlyingBird::<()>::new(FlyingBirdOptions {
        background: Some(16),
        dark: 16,
        light: 231,
        wing_background: 160,
        body_background: 220,
        belly_background: 214,
    });

    let look = flatten(&bird);
    assert_eq!(look.width(), 5);
    assert_eq!(look.height(), 2);
    // Should have some content
    assert!(!cell(&look, 0, 0).is_empty());
}