//! DeadCat element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::dead_cat::{DeadCat, DeadCatOptions};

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
fn visual_dead_cat() {
    init_tests();

    let cat = DeadCat::<()>::new(DeadCatOptions {
        width_cells: 9,
        height_cells: 3,
    });

    let look = flatten(&cat);
    assert_eq!(look.width(), 9);
    assert_eq!(look.height(), 3);
    assert_eq!(cat.elements.len(), 1);
}