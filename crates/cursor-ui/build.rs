//! The icon and the version that Windows shows for the program.
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/curseta.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    winresource::WindowsResource::new()
        .set_icon("assets/curseta.ico")
        .set("ProductName", "Curseta (pre-alpha)")
        .set("FileDescription", "Curseta")
        .set("CompanyName", "Nirela")
        .set("LegalCopyright", "MIT License")
        .compile()
}
