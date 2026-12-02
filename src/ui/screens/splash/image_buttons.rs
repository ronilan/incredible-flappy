use incredible::*;
use incredible_helpers_styling::*;
use crate::ui::assets::decode_png;

use crate::ui::state::{Phase, SelectedGame, State};
use crate::ui::elements::{ImageButton, ImageButtonKind, ImageButtonOptions};

fn image_button(kind: ImageButtonKind, handle: &str, game: SelectedGame) -> ImageButton<State> {
    let (normal, focused, hovered, activated) = match kind {
        ImageButtonKind::Basic => (
            decode_png(include_bytes!("../../../../assets/basic.png")),
            decode_png(include_bytes!("../../../../assets/basic_focused.png")),
            decode_png(include_bytes!("../../../../assets/basic_hovered.png")),
            decode_png(include_bytes!("../../../../assets/basic_activated.png")),
        ),
        ImageButtonKind::Graze => (
            decode_png(include_bytes!("../../../../assets/graze.png")),
            decode_png(include_bytes!("../../../../assets/graze_focused.png")),
            decode_png(include_bytes!("../../../../assets/graze_hovered.png")),
            decode_png(include_bytes!("../../../../assets/graze_activated.png")),
        ),
        ImageButtonKind::Shoot => (
            decode_png(include_bytes!("../../../../assets/shoot.png")),
            decode_png(include_bytes!("../../../../assets/shoot_focused.png")),
            decode_png(include_bytes!("../../../../assets/shoot_hovered.png")),
            decode_png(include_bytes!("../../../../assets/shoot_activated.png")),
        ),
        ImageButtonKind::Back => (
            decode_png(include_bytes!("../../../../assets/back.png")),
            decode_png(include_bytes!("../../../../assets/back_focused.png")),
            decode_png(include_bytes!("../../../../assets/back_hovered.png")),
            decode_png(include_bytes!("../../../../assets/back_activated.png")),
        ),
        ImageButtonKind::Play => (
            decode_png(include_bytes!("../../../../assets/play.png")),
            decode_png(include_bytes!("../../../../assets/play_focused.png")),
            decode_png(include_bytes!("../../../../assets/play_hovered.png")),
            decode_png(include_bytes!("../../../../assets/play_activated.png")),
        ),
        ImageButtonKind::Pause => (
            decode_png(include_bytes!("../../../../assets/pause.png")),
            decode_png(include_bytes!("../../../../assets/pause_focused.png")),
            decode_png(include_bytes!("../../../../assets/pause_hovered.png")),
            decode_png(include_bytes!("../../../../assets/pause_activated.png")),
        ),
    };
    let btn = ImageButton::<State>::new(ImageButtonOptions {
        normal,
        focused,
        hovered,
        activated,
        ..Default::default()
    });
    btn.handle(handle)
        .showed(false)
        .pointer(Some(PointerShape::Pointer))
        .focused(false);
    // Hovering steers splash focus; on_state paints the hint from it.
    btn.on_change(move |_el, state: &mut State, event| {
        if state.phase == Phase::Splash && event.changes.contains(&Change::Hovered(true)) {
            state.focus = Some(game);
        }
    });
    btn
}

/// Builds the kitty-mode image twins of the game buttons.
/// Unpositioned; the composer lays out the row.
pub fn build_image_buttons() -> [ImageButton<State>; 3] {
    [
        image_button(ImageButtonKind::Basic, "game_basic_image", SelectedGame::Classic),
        image_button(ImageButtonKind::Graze, "game_graze_image", SelectedGame::Busy),
        image_button(ImageButtonKind::Shoot, "game_shoot_image", SelectedGame::Invaders),
    ]
}
