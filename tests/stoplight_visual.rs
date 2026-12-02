//! Stoplight element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::stoplight::Stoplight;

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
fn visual_stoplight_lit_1() {
    init_tests();

    let stoplight = Stoplight::<()>::new(10, 20);
    stoplight.set_lit(1);

    let look = flatten(&stoplight);
    assert_eq!(look.width(), 5);
    assert_eq!(look.height(), 1);
    assert_eq!(cell(&look, 0, 0), "●");
    assert_eq!(cell(&look, 2, 0), "○");
    assert_eq!(cell(&look, 4, 0), "○");
}

#[test]
fn visual_stoplight_lit_3() {
    init_tests();

    let stoplight = Stoplight::<()>::new(10, 20);
    stoplight.set_lit(3);

    let look = flatten(&stoplight);
    assert_eq!(cell(&look, 0, 0), "●");
    assert_eq!(cell(&look, 2, 0), "●");
    assert_eq!(cell(&look, 4, 0), "●");
}