//! FlowerStem element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::flower_stem::{FlowerStem, FlowerStemOptions};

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
fn visual_flower_stem_middle_column() {
    init_tests();

    let stem = FlowerStem::<()>::new(FlowerStemOptions {
        height: 6,
        stem_color: 34,
        leaf_color: 40,
    });

    let look = flatten(&stem);
    assert_eq!(look.width(), 3);
    assert_eq!(look.height(), 6);
    // Middle column (x=1) should have background
    for y in 0..6 {
        assert_eq!(look.blocks()[y][1].decor.background.get(), Some(34.into()));
    }
}