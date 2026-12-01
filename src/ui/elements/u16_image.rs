use std::cell::Cell;

use incredible::*;
use incredible_elements::{Image, ImageData};
use incredible_macros_decl::element;

pub const DIGIT_WIDTH_CELLS: usize = 3;
pub const DIGIT_HEIGHT_CELLS: usize = 3;

#[derive(Clone, Debug)]
pub struct U16ImageOptions {
    pub digit_width: usize,
    pub digit_height: usize,
    pub digit_images: [ImageData; 10],
}

impl Default for U16ImageOptions {
    fn default() -> Self {
        let empty = ImageData {
            bytes: Vec::new(),
            width_px: 0,
            height_px: 0,
        };
        Self {
            digit_width: DIGIT_WIDTH_CELLS,
            digit_height: DIGIT_HEIGHT_CELLS,
            digit_images: [
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty.clone(),
                empty,
            ],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct U16ImageState {
    pub value: Cell<u16>,
}

element! {
  pub struct U16Image<S> {
      options: U16ImageOptions = U16ImageOptions::default(),
      internal_state: U16ImageState = U16ImageState::default(),
  }
}

impl<S: Clone + PartialEq> U16Image<S> {
    pub fn new(options: U16ImageOptions) -> Self {
        let mut el = Self::blank();
        el.options = options;

        el.internal_on_change(|el, _, _event| {
            el.draw();
        });
        el.refresh();

        el
    }

    /// Rebuilds the digit images for the current value.
    pub fn refresh(&self) {
        let _ = self.elements.saot::<Image<S>>();

        let mut cursor: usize = 0;
        for ch in self.internal_state.value.get().to_string().chars() {
            // Narrow 1 renders one cell slimmer than the standard width.
            let w = if ch == '1' {
                self.options.digit_width.saturating_sub(1)
            } else {
                self.options.digit_width
            };
            let img = Image::<S>::new();
            let digit = ch as usize - '0' as usize;
            img.width(w)
                .height(self.options.digit_height)
                .data(self.options.digit_images[digit].clone())
                .x(cursor as isize)
                .y(0)
                .capture(Capture::all())
                .fused(true);
            cursor += img.visual.look.width();
            self.add(img);
        }
        self.look(Look::from((cursor, self.options.digit_height, ' ')));
        self.draw();
    }
}

impl<S: Clone + PartialEq> U16Image<S> {
    /// Sets the displayed value.
    pub fn value(&self, value: u16) -> &Self {
        self.internal_state.value.set(value);
        self.refresh();
        self
    }

    /// Gets the displayed value.
    pub fn get_value(&self) -> u16 {
        self.internal_state.value.get()
    }
}


