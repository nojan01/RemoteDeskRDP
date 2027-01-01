fn main() {
    println!("cargo:rerun-if-changed=src/playback.c");
    cc::Build::new().file("src/playback.c").compile("playback");
    println!("cargo:rustc-link-lib=framework=AudioToolbox");
    tauri_build::build()
}
