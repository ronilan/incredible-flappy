//! Sparkle element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::sparkle::{Sparkle, SparkleOptions};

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
fn visual_sparkle_initial_empty() {
    init_tests();

    let sparkle = Sparkle::<()>::new(SparkleOptions { color: 231 });

    let look = flatten(&sparkle);
    // Initial look is empty (star appears after first loop tick)
    assert_eq!(look.width(), 0);
    assert_eq!(look.height(), 0);
    assert_eq!(cell(&look, 0, 0), "");
}