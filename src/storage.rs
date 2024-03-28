use web_sys::{Request, RequestInit, RequestMode};

pub(crate) struct Storage {}

impl firefly_runtime::Storage<File> for Storage {
    fn open_file(&self, path: &[&str]) -> Option<File> {
        let mut opts = RequestInit::new();
        opts.method("GET");
        opts.mode(RequestMode::SameOrigin);
        let url = path.join("/");
        let request = Request::new_with_str_and_init(&url, &opts).unwrap();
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
