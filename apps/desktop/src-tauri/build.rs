fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=x-spec.manifest");
        let manifest: String = include_str!("x-spec.manifest")
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("");
        let attrs = tauri_build::Attributes::new().windows_attributes(
            tauri_build::WindowsAttributes::new().app_manifest(manifest),
        );
        if let Err(err) = tauri_build::try_build(attrs) {
            eprintln!("tauri_build failed: {err}");
            std::process::exit(1);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        tauri_build::build();
    }
}
