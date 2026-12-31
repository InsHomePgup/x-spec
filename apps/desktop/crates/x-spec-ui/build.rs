fn main() {
    println!("cargo:rerun-if-changed=../../ui");
    println!("cargo:rerun-if-changed=../../assets/icons");
    if let Err(err) = slint_build::compile("../../ui/app.slint") {
        eprintln!("Failed to compile Slint UI: {err}");
        std::process::exit(1);
    }
}
