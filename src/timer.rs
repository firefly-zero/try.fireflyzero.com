pub struct Timer {
    perf:  web_sys::Performance,
    start: u64,
}

impl Timer {
    pub(crate) fn new(window: &web_sys::Window) -> Self {
        let perf = window.performance().unwrap();
        let start = perf.now() as u64;
        Self { perf, start }
    }
}

impl firefly_runtime::Timer for Timer {
    fn now(&self) -> firefly_runtime::Time {
        let now = self.perf.now() as u64 - self.start;
        firefly_runtime::Time::from_ticks(now as u32)
    }

    fn delay(&self, _: firefly_runtime::Delay) {
        // TODO: figure out a way to sleep the thread
        // ...
    }
}
