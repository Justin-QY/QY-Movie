use std::path::Path;
use std::process::Command;

fn main() {
    #[cfg(windows)]
    {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
        let primary = std::env::var("CARGO_PRIMARY_PACKAGE").is_ok();

        if target_env == "gnu" && primary {
            let rc = Path::new(&manifest).join("assets").join("icon.rc");
            let obj = Path::new(&out_dir).join("icon.o");
            let status = Command::new("windres")
                .arg(format!("-I{}", manifest))
                .arg("-O")
                .arg("coff")
                .arg("-o")
                .arg(&obj)
                .arg(&rc)
                .status();
            match status {
                Ok(s) if s.success() => {
                    // Link the resource object directly; a static library would
                    // let GNU ld discard the unreferenced .rsrc section.
                    println!("cargo:rustc-link-arg-bins={}", obj.display());
                }
                other => println!("cargo:warning=windres failed: {other:?}"),
            }
        } else {
            let mut res = winres::WindowsResource::new();
            res.set_toolkit_path(&manifest);
            res.set_resource_file("assets/icon.rc");
            res.set("ProductName", "QY MOVIE");
            res.set(
                "FileDescription",
                "QY MOVIE - Windows desktop video aggregator",
            );
            res.set("LegalCopyright", "AGPL-3.0");
            if let Err(err) = res.compile() {
                println!("cargo:warning=icon resource not embedded: {err}");
            }
        }

        println!("cargo:rerun-if-changed=assets/icon.rc");
        println!("cargo:rerun-if-changed=assets/qy-movie.ico");
    }
}
