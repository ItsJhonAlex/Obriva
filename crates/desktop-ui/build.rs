use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let icon = manifest_dir.join("../../assets/obriva.ico");
    let png = manifest_dir.join("../../assets/obriva.png");

    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", png.display());
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let icon = icon
        .canonicalize()
        .unwrap_or(icon)
        .to_string_lossy()
        .into_owned();

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(&icon);
    resource.set("ProductName", "Obriva");
    resource.set("FileDescription", "Obriva");
    resource.set("InternalName", "obriva");
    resource.set("OriginalFilename", "obriva.exe");
    if let Err(error) = resource.compile() {
        panic!("failed to embed the Obriva Windows icon resource: {error}");
    }
}
