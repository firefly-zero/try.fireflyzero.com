mod display;

use display::{make_canvas, Display};
use embedded_graphics::pixelcolor::Rgb888;
use firefly_device::*;
use firefly_runtime::*;
use std::cell::Cell;
use wasm_bindgen::prelude::*;

static mut RUNTIME: Cell<Option<Runtime<Display, Rgb888>>> = Cell::new(None);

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
    let display = Display::new(context);
    let device = DeviceImpl::new(std::path::PathBuf::new());
    let config = RuntimeConfig {
        id: None,
        device,
        display,
        net_handler: NetHandler::None,
    };
    let mut runtime = unwrap(Runtime::new(config));
    unwrap(runtime.start());
    unsafe {
        RUNTIME.set(Some(runtime));
    };
}

#[wasm_bindgen]
pub fn update_frame() {
    let mut runtime = match unsafe { RUNTIME.replace(None) } {
        Some(runtime) => runtime,
        None => return,
    };
    let exit = unwrap(runtime.update());
    if exit {
        // Exit requested. Finalize runtime and start a new one.
        let config = runtime.into_config();
        let mut runtime = unwrap(Runtime::new(config));
        unwrap(runtime.start());
        unsafe { RUNTIME.set(Some(runtime)) };
    } else {
        // Put runtime back.
        unsafe { RUNTIME.set(Some(runtime)) }
    }
}
