fn main() {
    if let Err(err) = slint_build::compile("ui/app.slint") {
        eprintln!("Failed to compile Slint UI: {err}");
        std::process::exit(1);
    }

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/x-spec.rc");
        println!("cargo:rerun-if-changed=assets/x-spec-dev.rc");
        println!("cargo:rerun-if-changed=assets/x-spec.manifest");
        println!("cargo:rerun-if-changed=assets/icons/icon.ico");
        println!("cargo:rerun-if-env-changed=X_SPEC_NO_UAC");

        let skip_uac = std::env::var("X_SPEC_NO_UAC").as_deref() == Ok("1");
        let rc = if skip_uac {
            "assets/x-spec-dev.rc"
        } else {
            "assets/x-spec.rc"
        };

        #[cfg(target_os = "windows")]
        {
            if let Err(err) = embed_resource::compile(rc, embed_resource::NONE).manifest_optional() {
                eprintln!("Failed to embed Windows resources ({rc}): {err}");
                std::process::exit(1);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = rc;
    }
}
