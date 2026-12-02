//! Bushing element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::bushing::{Bushing, BushingOptions};

fn cell(look: &Look, x: usize, y: usize) -> String {
    match look.blocks()[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_bushing_segments() {
    init_tests();

    let bushing = Bushing::<()>::new(BushingOptions {
        background: 34,
        segments: [34, 35, 35, 35, 34, 34, 34, 34],
    });

    let look = flatten(&bushing);
    assert_eq!(look.width(), 8);
    assert_eq!(look.height(), 1);
    for x in 0..8 {
        assert_eq!(look.blocks()[0][x].decor.background.get(), Some(bushing.options.segments[x].into()));
    }
}