//! FlowerBud element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::flower_bud::{FlowerBud, FlowerBudOptions};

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
fn visual_flower_bud_default() {
    init_tests();

    let bud = FlowerBud::<()>::new(FlowerBudOptions {
        width: 5,
        height: 5,
        color: Some(129),
        ..Default::default()
    });

    let look = flatten(&bud);
    assert_eq!(look.width(), 5);
    assert_eq!(look.height(), 5);
    // Center should have '.'
    assert_eq!(cell(&look, 2, 2), ".");
    // Edges should have content
    assert!(!cell(&look, 0, 2).is_empty());
    assert!(!cell(&look, 4, 2).is_empty());
}