//! Bullet element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::bullet::{Bullet, BulletOptions};

fn cell(look: &Look, x: usize, y: usize) -> String {
    match look.blocks()[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_bullet_has_char() {
    init_tests();

    let bullet = Bullet::<()>::new(BulletOptions { color: 231 });

    let look = flatten(&bullet);
    assert_eq!(look.width(), 1);
    assert_eq!(look.height(), 1);
    assert_eq!(cell(&look, 0, 0), "▄");
}