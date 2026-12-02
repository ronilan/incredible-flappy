use crate::ui::state::State;
use crate::ui::elements::{Scenery, SceneryOptions};
use crate::ui::theme::{BUILDINGS_COLOR, BUSH_BACKGROUND, BUSH_COLOR, FLOOR_BACKGROUND};

/// Builds the ground tile. Unpositioned; the composer places it.
pub fn build_scenery() -> Scenery<State> {
    Scenery::<State>::new(SceneryOptions {
        floor_background: FLOOR_BACKGROUND,
        bush_background: BUSH_BACKGROUND,
        bush_color: BUSH_COLOR,
        building_color: BUILDINGS_COLOR,
    })
}
