#![cfg_attr(not(test), no_std)]

mod display;
mod timer;

use display::*;
use timer::Timer;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let context = make_canvas(&document);
    let display = Display::new(context);
    let timer = Timer::new(&window);
    _ = display;
    _ = timer;
}
