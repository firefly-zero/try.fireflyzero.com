use core::convert::Infallible;
use embedded_graphics::pixelcolor::{Rgb888, RgbColor};
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use firefly_runtime::*;
use wasm_bindgen::prelude::*;
use web_sys::ImageData;

const WIDTH: usize = firefly_runtime::WIDTH;
const HEIGHT: usize = firefly_runtime::HEIGHT;
const SCALE: usize = 2;
const CANVAS_WIDTH: usize = WIDTH * SCALE;
const CANVAS_HEIGHT: usize = HEIGHT * SCALE;

pub(crate) fn make_canvas(document: &web_sys::Document) -> web_sys::CanvasRenderingContext2d {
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
    context: web_sys::CanvasRenderingContext2d,
    raw: Vec<u8>,
}

impl Display {
    pub(crate) fn new(context: web_sys::CanvasRenderingContext2d) -> Self {
        Self {
            context,
            raw: vec![0; CANVAS_WIDTH * CANVAS_HEIGHT * 4],
        }
    }

    fn flush(&self) {
        let image_data = ImageData::new_with_u8_clamped_array(
            wasm_bindgen::Clamped(&self.raw), //
            CANVAS_WIDTH as u32,
        )
        .unwrap();
        self.context.put_image_data(&image_data, 0., 0.).unwrap();
    }
}

impl FireflyDisplay for Display {
    type Error = Infallible;

    fn render_fb(&mut self, frame: &mut FrameBuffer) -> Result<(), Self::Error> {
        frame.draw(self)
    }

    fn rotate(&mut self, _rotate: bool) {
        // ...
    }

    fn set_brightness(&mut self, _brightness: u8) {
        // ...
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
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let size = Size::new(WIDTH as u32, HEIGHT as u32);
        let bounding_box = Rectangle::new(Point::new(0, 0), size);
        for Pixel(point, rgb) in pixels.into_iter() {
            if bounding_box.contains(point) {
                let rgb_slice = &[rgb.r(), rgb.g(), rgb.b(), 255];
                let py = point.y as usize;
                let px = point.x as usize;

                let x_offset = px * 4 * SCALE;
                for y in 0..SCALE {
                    let y_offset = py * 4 * CANVAS_WIDTH * SCALE + y * 4 * CANVAS_WIDTH;
                    for x in 0..SCALE {
                        let pixel_offset = y_offset + x_offset + x * 4;
                        self.raw[pixel_offset..pixel_offset + 4].copy_from_slice(rgb_slice);
                    }
                }
            }
        }
        self.flush();
        Ok(())
    }
}
