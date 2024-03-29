use web_sys::XmlHttpRequest;

pub(crate) struct Storage {}

impl firefly_runtime::Storage<File> for Storage {
    fn open_file(&self, path: &[&str]) -> Option<File> {
        let req = XmlHttpRequest::new().unwrap();
        let url = path.join("/");
        // req.responseType = "blob";
        req.open_with_async("GET", &url, false).unwrap();
        req.send().unwrap();
        // let mut opts = RequestInit::new();
        // opts.method("GET");
        // opts.mode(RequestMode::SameOrigin);
        // let request = Request::new_with_str_and_init(&url, &opts).unwrap();
        // let window = web_sys::window().unwrap();
        // let promise = window.fetch_with_request(&request);
        // promise.then(cb)
        todo!()
    }
}

struct File {}

impl embedded_io::Read for File {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        todo!()
    }
}

impl embedded_io::ErrorType for File {
    type Error = embedded_io::ErrorKind;
}

impl wasmi::Read for File {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, wasmi::ReadError> {
        todo!()
    }
}
