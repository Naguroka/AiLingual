fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/ailingual_icon.ico");
        res.compile().unwrap();
    }
}
