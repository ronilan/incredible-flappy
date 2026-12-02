//! Scenery element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::scenery::{Scenery, SceneryOptions};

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
fn visual_scenery_children() {
    init_tests();

    let scenery = Scenery::<()>::new(SceneryOptions {
        floor_background: 22,
        bush_background: 34,
        bush_color: 40,
        building_color: 244,
    });

    let look = flatten(&scenery);
    assert_eq!(look.width(), 80);
    assert_eq!(look.height(), 9);
    assert_eq!(scenery.elements.len(), 3); // floor, buildings, bushes
}