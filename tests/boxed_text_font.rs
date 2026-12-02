//! BoxedTextFont element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::boxed_text_font::{BoxedTextFont, BoxedTextFontOptions};

#[test]
fn boxed_text_font_default_instantiates() {
    init_tests();

    let font = BoxedTextFont::<()>::default();
    assert_eq!(font.get_handle(), "boxed_text_font");
    assert_eq!(font.options.background, 0);
    assert_eq!(font.options.foreground, 0);
}

#[test]
fn boxed_text_font_new_stores_colors() {
    init_tests();

    let font = BoxedTextFont::<()>::new(BoxedTextFontOptions {
        background: 16,
        foreground: 15,
    });
    assert_eq!(font.get_handle(), "boxed_text_font");
    assert_eq!(font.options.background, 16);
    assert_eq!(font.options.foreground, 15);
}
