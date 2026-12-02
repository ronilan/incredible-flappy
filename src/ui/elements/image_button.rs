use incredible::*;
use incredible_elements::{Image, ImageData};
use incredible_macros_decl::element;

pub const IMAGE_BUTTON_HEIGHT_CELLS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageButtonKind {
    Basic,
    Graze,
    Shoot,
    Back,
    Play,
    Pause,
}

#[derive(Clone, Debug)]
pub struct ImageButtonOptions {
    pub normal: ImageData,
    pub hovered: ImageData,
    pub activated: ImageData,
    pub focused: ImageData,
    pub height: usize,
}

impl Default for ImageButtonOptions {
    fn default() -> Self {
        let empty = ImageData {
            bytes: Vec::new(),
            width_px: 0,
            height_px: 0,
        };
        Self {
            normal: empty.clone(),
            hovered: empty.clone(),
            activated: empty.clone(),
            focused: empty,
            height: IMAGE_BUTTON_HEIGHT_CELLS,
        }
    }
}

element! {
  pub struct ImageButton<S> {
      options: ImageButtonOptions = ImageButtonOptions::default(),
  }
}

impl<S: Clone + PartialEq + 'static> ImageButton<S> {
    pub fn new(options: ImageButtonOptions) -> Self {
        let mut el = Self::blank();
        el.options = options;

        // All four states preloaded in variant order: normal,
        // focused, hovered, activated. Visibility rotates between them.
        let images = [
            el.options.normal.clone(),
            el.options.focused.clone(),
            el.options.hovered.clone(),
            el.options.activated.clone(),
        ];
        let mut w = 0;
        let mut h = 0;
        for (i, img_data) in images.into_iter().enumerate() {
            let img = Image::<S>::new();
            img.height(el.options.height)
                .data(img_data)
                .x(el.get_x())
                .y(el.get_y())
                .capture(Capture::all())
                .fused(true);
            if i == 0 {
                w = img.visual.look.width();
                h = img.visual.look.height();
            }
            el.add(img);
        }
        // Base layer on; decorate owns the rest from here.
        for (i, img) in el.elements.cot::<Image<S>>().into_iter().enumerate() {
            img.showed(i == 0);
        }
        el.look(Look::from((w, h, ' '))).handle("image_button");

        el.renderer.decorate.set(|el| {
            el.image_button_decorate();
        });

        el
    }

    /// Rotates visibility between the four preloaded states, following
    /// the framework status precedence (focused < hovered < activated).
    /// Authoritative every pass; only writes on actual flips.
    fn image_button_decorate(&self) {
        let status = self.status();
        let variant = if status.activated.get() {
            3
        } else if status.hovered.get() {
            2
        } else if status.focused.get() {
            1
        } else {
            0
        };
        for (i, img) in self.elements.cot::<Image<S>>().into_iter().enumerate() {
            if img.status().showed.get() != (i == variant as usize) {
                img.showed(i == variant as usize);
            }
        }
    }
}

impl<S: Clone + PartialEq + 'static> Default for ImageButton<S> {
    fn default() -> Self {
        Self::new(ImageButtonOptions::default())
    }
}
