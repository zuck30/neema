fn main() {
    // Re-embed frontend assets whenever trunk writes a new dist build.
    println!("cargo:rerun-if-changed=../crates/ui/dist");
    println!("cargo:rerun-if-changed=../crates/ui/dist/index.html");
    tauri_build::build();
}
