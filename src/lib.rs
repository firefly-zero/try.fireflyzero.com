mod display;

use display::{make_canvas, Display};
use firefly_device::*;
use firefly_runtime::*;
use std::str::FromStr;
use wasm_bindgen::prelude::*;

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
    let mut config = RuntimeConfig {
        id: Some(FullID::new(
            heapless::String::from_str("sys").unwrap(),
            heapless::String::from_str("input-test").unwrap(),
        )),
        device,
        display,
    };
    let mut runtime = unwrap(Runtime::new(config));
    console_log("starting");
    unwrap(runtime.start());
    console_log("updating");
    unwrap(runtime.update());
    console_log("finished");
}
