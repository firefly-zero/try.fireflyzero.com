use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::{OriginDimensions, Point, Size};
use embedded_graphics::pixelcolor::{Rgb888, RgbColor};
use embedded_graphics::primitives::Rectangle;
use embedded_graphics::Pixel;
use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;
use web_sys::{CanvasRenderingContext2d, Document, ImageData};

const WIDTH: usize = 320;
const HEIGHT: usize = 240;
const SCALE: usize = 2;
const PIXEL_SPACING: usize = 1;
const CANVAS_WIDTH: usize = WIDTH * SCALE + (WIDTH - 1) * PIXEL_SPACING;
const CANVAS_HEIGHT: usize = HEIGHT * SCALE + (HEIGHT - 1) * PIXEL_SPACING;

pub(crate) fn make_canvas(document: Document) -> CanvasRenderingContext2d {
    let canvas = document.get_element_by_id("canvas").unwrap();
    let canvas: web_sys::HtmlCanvasElement = canvas
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| ())
        .unwrap();
    canvas.set_width(CANVAS_WIDTH as u32);
    canvas.set_height(CANVAS_HEIGHT as u32);

    canvas
        .get_context("2d")
        .unwrap()
        .unwrap()
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .unwrap()
}

pub(crate) struct Display {
    context: CanvasRenderingContext2d,
    backing: [u8; CANVAS_WIDTH * CANVAS_HEIGHT],
}

impl Display {
    pub(crate) fn new(context: CanvasRenderingContext2d) -> Self {
        Self {
            context,
            backing: [0; CANVAS_WIDTH * CANVAS_HEIGHT],
        }
    }

    fn flush(&self) -> Result<(), ()> {
        let image_data = ImageData::new_with_u8_clamped_array(
            Clamped(&self.backing), //
            CANVAS_WIDTH as u32,
        )
        .unwrap();
        self.context.put_image_data(&image_data, 0., 0.).unwrap();
        Ok(())
    }
}

impl OriginDimensions for Display {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

/// Based on [embedded-graphics-web-simulator] (no license).
///
/// [embedded-graphics-web-simulator]: https://github.com/rahul-thakoor/embedded-graphics-web-simulator
impl DrawTarget for Display {
    type Color = Rgb888;
    type Error = ();

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let pitch = SCALE + PIXEL_SPACING;
        let size = Size::new(WIDTH as u32, HEIGHT as u32);
        let bounding_box = Rectangle::new(Point::new(0, 0), size);
        for Pixel(point, rgb) in pixels.into_iter() {
            if bounding_box.contains(point) {
                let rgb_slice = &[rgb.r(), rgb.g(), rgb.b(), 255];
                let py = point.y as usize;
                let px = point.x as usize;

                let x_offset = px * 4 * pitch;
                for y in 0..SCALE {
                    let y_offset = py * 4 * CANVAS_WIDTH * pitch + y * 4 * CANVAS_WIDTH;
                    for x in 0..SCALE {
                        let pixel_offset = y_offset + x_offset + x * 4;
                        self.backing[pixel_offset..pixel_offset + 4].copy_from_slice(rgb_slice);
                    }
                }
            }
        }
        self.flush()
    }
}
