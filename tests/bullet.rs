//! Bullet element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::bullet::{Bullet, BulletOptions};

#[test]
fn bullet_default_instantiates() {
    init_tests();

    let bullet = Bullet::<()>::default();
    assert_eq!(bullet.get_handle(), "bullet");
    assert_eq!(bullet.options.color, 0);
}

#[test]
fn bullet_new_stores_color() {
    init_tests();

    let bullet = Bullet::<()>::new(BulletOptions { color: 231 });
    assert_eq!(bullet.get_handle(), "bullet");
    assert_eq!(bullet.options.color, 231);
}
