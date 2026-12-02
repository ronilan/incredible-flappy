use crate::ui::state::State;
use crate::ui::elements::{Scenery, SceneryOptions};
use crate::ui::theme::BUILDINGS_COLOR;

/// Builds the ground tile. Unpositioned; the composer places it.
pub fn build_scenery() -> Scenery<State> {
    Scenery::<State>::new(SceneryOptions {
        building_color: BUILDINGS_COLOR,
        ..Default::default()
    })
}
