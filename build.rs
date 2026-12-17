fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/duck.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/duck.ico")
            .set("ProductName", "Duck Timer")
            .set("FileDescription", "Duck Timer")
            .compile()
            .unwrap();
    }
}
