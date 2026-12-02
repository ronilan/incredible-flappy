//! Buildings element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::buildings::{Buildings, BuildingsOptions};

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
fn visual_buildings_skyline() {
    init_tests();

    let buildings = Buildings::<()>::new(BuildingsOptions {
        color: 244,
        width: 80,
    });

    let look = flatten(&buildings);
    assert_eq!(look.width(), 80);
    assert_eq!(look.height(), 5); // BUILDINGS_STR has 5 lines
    // Should have some content in the skyline
    assert!(!cell(&look, 0, 0).is_empty() || !cell(&look, 10, 0).is_empty());
}