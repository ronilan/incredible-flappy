use crate::{platform, ui::app, ui::state};

pub fn run() -> incredible::tui::DeferredValue<state::State> {
    platform::init();
    app::build().run(app::boot())
}
