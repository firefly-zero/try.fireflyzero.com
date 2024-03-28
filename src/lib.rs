#![cfg_attr(not(test), no_std)]

mod display;
mod input;
mod storage;
mod timer;

use display::*;
use input::Input;
use timer::Timer;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let context = make_canvas(&document);
    let display = Display::new(context);
    let timer = Timer::new(&window);
    let input = Input::new();
    _ = display;
    _ = timer;
    _ = input;
}
