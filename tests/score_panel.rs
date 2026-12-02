//! ScorePanel element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_elements::ImageData;
use incredible_flappy::ui::elements::score_panel::{ScorePanel, ScorePanelOptions};

fn empty_image_data() -> ImageData {
    ImageData {
        bytes: Vec::new(),
        width_px: 0,
        height_px: 0,
    }
}

#[test]
fn score_panel_default_instantiates() {
    init_tests();

    let panel = ScorePanel::<()>::default();
    assert_eq!(panel.get_handle(), "score_panel");
}

#[test]
fn score_panel_new_stores_options() {
    init_tests();

    let panel = ScorePanel::<()>::new(ScorePanelOptions {
        background: Color::Ansi(229),
        text_color: Color::Ansi(16),
        label_background: (219, 218, 150),
        frame_image: empty_image_data(),
    });
    assert_eq!(panel.get_handle(), "score_panel");
    assert_eq!(panel.options.background, Color::Ansi(229));
    assert_eq!(panel.options.text_color, Color::Ansi(16));
    assert_eq!(panel.options.label_background, (219, 218, 150));
}
