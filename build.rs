use std::env;

fn main() {
    println!("cargo:rerun-if-changed=assets/gta6-save-transfer.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/gta6-save-transfer.ico");
        resource
            .compile()
            .expect("failed to embed the Windows application icon");
    }
}
