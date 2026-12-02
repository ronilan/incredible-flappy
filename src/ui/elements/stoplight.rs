use std::cell::Cell;

use incredible::*;
use incredible_elements::{Label, LabelOptions};
use incredible_helpers_styling::*;
use incredible_macros_decl::element;

#[derive(Clone, Debug)]
pub struct StoplightState {
    pub lit: Cell<u8>,
}

element! {
  pub struct Stoplight<S> {
      internal_state: StoplightState = StoplightState { lit: Cell::new(0) },
      lit_color: Cell<u8> = Cell::new(0),
      dim_color: Cell<u8> = Cell::new(0),
  }
}

impl<S: Clone + PartialEq> Stoplight<S> {
    pub fn new(lit_color: u8, dim_color: u8) -> Self {
        let el = Self::blank();
        el.lit_color.set(lit_color);
        el.dim_color.set(dim_color);
        el.handle("stoplight");
        el.refresh();
        el
    }

    /// Rebuilds the three cells with the first `lit` filled green.
    pub fn refresh(&self) {
        let _ = self.elements.saot::<Label<S>>();

        let lit = self.internal_state.lit.get().min(3) as usize;
        for i in 0..3 {
            let cell = Label::<S>::new(LabelOptions::default());
            cell.text(if i < lit { "●" } else { "○" });
            cell.color(Some(Color::Ansi(if i < lit {
                self.lit_color.get()
            } else {
                self.dim_color.get()
            })));
            cell.x(i as isize * 2).y(0);
            cell.capture(Capture::all()).fused(true);
            self.add(cell);
        }
        self.look(Look::from((5, 1, ' ')));
        self.draw();
    }

    /// Sets how many of the three cells burn green.
    pub fn set_lit(&self, lit: u8) -> &Self {
        self.internal_state.lit.set(lit.min(3));
        self.refresh();
        self
    }

    /// Swaps the lit color, e.g. on palette changes.
    pub fn set_lit_color(&self, lit_color: u8) -> &Self {
        self.lit_color.set(lit_color);
        self.refresh();
        self
    }

    /// Swaps the dim color.
    #[allow(dead_code)]
    pub fn set_dim_color(&self, dim_color: u8) -> &Self {
        self.dim_color.set(dim_color);
        self.refresh();
        self
    }
}

impl<S: Clone + PartialEq> Default for Stoplight<S> {
    fn default() -> Self {
        Self::new(0, 0)
    }
}
