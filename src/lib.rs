#![cfg_attr(not(test), no_std)]

mod display;

use display::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() {
    let document = web_sys::window().unwrap().document().unwrap();
    let context = make_canvas(document);
    let display = Display::new(context);
    _ = display;
}
