//! Score element visual tests.

mod common;
use common::*;

use incredible::flatten;
use incredible_flappy::ui::elements::score::{Score, ScoreOptions};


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