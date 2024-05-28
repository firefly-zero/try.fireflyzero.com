mod display;

use display::{make_canvas, Display};
use embedded_graphics::pixelcolor::Rgb888;
use firefly_device::*;
use firefly_runtime::*;
use std::cell::OnceCell;
use std::str::FromStr;
use wasm_bindgen::prelude::*;

static mut RUNTIME: OnceCell<Runtime<Display, Rgb888>> = OnceCell::new();

#[wasm_bindgen]
extern {
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn console_log(msg: &str);
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(msg: &str);
}

fn unwrap<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    match r {
        Ok(v) => v,
        Err(err) => {
            console_error(&format!("PANIC: {err}"));
            panic!("{err}");
        }
    }
}

#[wasm_bindgen(start)]
pub fn run() {
    let window = web_sys::window().expect("no window");
    let document = window.document().expect("no document");
    let context = make_canvas(&document);
    let mut display = Display::new(context);
    let device = DeviceImpl::new();
    let config = RuntimeConfig {
        id: Some(FullID::new(
            heapless::String::from_str("sys").unwrap(),
            heapless::String::from_str("input-test").unwrap(),
        )),
        device,
        display,
    };
    let mut runtime = unwrap(Runtime::new(config));
    unwrap(runtime.start());
    unsafe {
        RUNTIME.set(runtime);
    };
}

#[wasm_bindgen]
pub fn update_frame() {
    let runtime = unsafe { RUNTIME.get_mut() }.unwrap();
    unwrap(runtime.update());
}
