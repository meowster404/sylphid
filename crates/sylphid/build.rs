fn main() {
    #[cfg(target_os = "windows")]
    {
        let ico = std::path::Path::new("../../assets/icons/windows/sylphid.ico");
        println!("cargo:rerun-if-changed={}", ico.display());
        if ico.is_file() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon(ico.to_str().expect("valid icon path"));
            if let Err(err) = res.compile() {
                println!("cargo:warning=failed to embed Windows icon: {err}");
            }
        }
    }
}
