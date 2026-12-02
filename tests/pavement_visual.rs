//! Pavement element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::pavement::{Pavement, PavementOptions};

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
fn visual_pavement_segments() {
    init_tests();

    let pavement = Pavement::<()>::new(PavementOptions {
        background: 34,
        width: 10,
        step: 6,
    });

    let look = flatten(&pavement);
    assert_eq!(look.width(), 10);
    assert_eq!(look.height(), 1);
    assert_eq!(pavement.elements.len(), 10);
}