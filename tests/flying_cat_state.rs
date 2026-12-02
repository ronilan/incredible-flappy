//! FlyingCat element state tests.

mod common;
use common::*;

use incredible::*;
use incredible_elements::Image;
use incredible_flappy::ui::elements::flying_cat::FlyingCat;

fn image_showed(cat: &FlyingCat<()>, handle: &str) -> bool {
    cat.elements
        .cot::<Image<()>>()
        .into_iter()
        .find(|img| img.get_handle() == handle)
        .map(|img| img.status().showed.get())
        .unwrap_or(false)
}

#[test]
fn flying_cat_set_rising_shows_up_image() {
    init_tests();

    let cat = FlyingCat::<()>::default();
    cat.set_rising(true);
    assert!(image_showed(&cat, "flying_cat_up"));
    assert!(!image_showed(&cat, "flying_cat_down"));
    assert!(!image_showed(&cat, "flying_cat_ready"));
}

#[test]
fn flying_cat_set_rising_shows_down_image() {
    init_tests();

    let cat = FlyingCat::<()>::default();
    cat.set_rising(false);
    assert!(!image_showed(&cat, "flying_cat_up"));
    assert!(image_showed(&cat, "flying_cat_down"));
    assert!(!image_showed(&cat, "flying_cat_ready"));
}

#[test]
fn flying_cat_show_ready_shows_ready_image() {
    init_tests();

    let cat = FlyingCat::<()>::default();
    cat.show_ready();
    assert!(!image_showed(&cat, "flying_cat_up"));
    assert!(!image_showed(&cat, "flying_cat_down"));
    assert!(image_showed(&cat, "flying_cat_ready"));
}
