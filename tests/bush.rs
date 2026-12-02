//! Bush element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::bush::{Bush, BushOptions};

#[test]
fn bush_new_stores_options() {
    init_tests();

    let bush = Bush::<()>::new(BushOptions {
        index: 5,
        background: 34,
        color: 40,
    });
    assert_eq!(bush.get_handle(), "bush");
    assert_eq!(bush.options.index, 5);
    assert_eq!(bush.options.background, 34);
    assert_eq!(bush.options.color, 40);
}
