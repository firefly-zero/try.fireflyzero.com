mod display;

use display::{make_canvas, Display};
use embedded_graphics::pixelcolor::{Rgb888, RgbColor};
use embedded_graphics::primitives::StyledDrawable;
use firefly_device::*;
use firefly_runtime::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn run() {
    let window = web_sys::window().expect("no window");
    let document = window.document().expect("no document");
    let context = make_canvas(&document);
    let mut display = Display::new(context);
    // let circle = embedded_graphics::primitives::Circle::new(
    //     embedded_graphics::geometry::Point::new(40, 40),
    //     40,
    // );
    // let style = embedded_graphics::primitives::PrimitiveStyle::with_fill(Rgb888::RED);
    // circle
    //     .draw_styled(&style, &mut display)
    //     .expect("cannot draw");
    let device = DeviceImpl::new();
    let mut config = RuntimeConfig {
        id: None,
        device,
        display,
    };
    let runtime = Runtime::new(config);
}
