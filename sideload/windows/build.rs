// Gives Sideload.exe its icon and name in Explorer and the taskbar.
fn main() {
    println!("cargo:rerun-if-changed=assets/sideload.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/sideload.ico")
            .set("ProductName", "Sideload")
            .set("FileDescription", "Sideload")
            .set("CompanyName", "Sideload");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Couldn't add the icon: {e}");
        }
    }
}
