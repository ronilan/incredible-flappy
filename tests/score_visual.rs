//! Score element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::score::{Score, ScoreOptions};

fn cell(look: &Look, x: usize, y: usize) -> String {
    let blocks = look.blocks();
    if y >= blocks.len() || x >= blocks[y].len() {
        return String::new();
    }
    match blocks[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_score_dimensions() {
    init_tests();

    let score = Score::<()>::new(ScoreOptions {
        value: 42,
        background: 16,
        foreground: 15,
    });

    let look = flatten(&score);
    // Score uses BoxedTextFont with double frame (3x3 for "42")
    assert_eq!(look.width(), 6);
    assert_eq!(look.height(), 3);
    assert_eq!(score.elements.len(), 1); // one BoxedTextFont child
}