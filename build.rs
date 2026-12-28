use std::path::PathBuf;

#[path = "src/icon_art.rs"]
mod icon_art;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon_art.rs");

    generate_icon();
}

/// Writes a generated `icon.ico` to `OUT_DIR` and embeds it into the Windows
/// executable. The window icon is generated from the same code at runtime, so
/// no image files are ever shipped.
fn generate_icon() {
    let Some(out_dir) = std::env::var_os("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let icon_path = out_dir.join("icon.ico");
    if let Err(err) = std::fs::write(&icon_path, icon_art::build_ico()) {
        println!(
            "cargo:warning=failed to write {}: {err}",
            icon_path.display()
        );
        return;
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winres::WindowsResource::new();
    // Cross-compiling from Linux uses the MinGW-prefixed windres; native
    // Windows/MinGW builds keep winres' default `windres` discovery.
    let host = std::env::var("HOST").unwrap_or_default();
    let target = std::env::var("TARGET").unwrap_or_default();
    if host != target && target.starts_with("x86_64-") && target.ends_with("-gnu") {
        resource.set_windres_path("x86_64-w64-mingw32-windres");
    }
    resource.set_icon(&icon_path.to_string_lossy());
    resource.set("FileDescription", "Zapret 2 GUI — обход DPI-блокировок");
    resource.set("ProductName", "Zapret 2 GUI");
    resource.set("LegalCopyright", "MIT License");
    resource.set_language(0x0419); // ru-RU
                                   // A missing Windows SDK (rc.exe) must not break the build: the generated
                                   // icon is still used for the window at runtime.
    match resource.compile() {
        Ok(()) => {
            // GNU ld does not pull an unreferenced member out of a static
            // archive, so force the generated resource object into the link.
            if target.ends_with("-gnu") {
                println!("cargo:rustc-link-arg=-Wl,--whole-archive");
                println!("cargo:rustc-link-arg=-lresource");
                println!("cargo:rustc-link-arg=-Wl,--no-whole-archive");
            }
        }
        Err(err) => println!("cargo:warning=could not embed the executable icon: {err}"),
    }
}
