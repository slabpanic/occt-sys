use std::path::Path;

fn main() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("OCCT");
    println!("cargo:rustc-env=OCCT_SRC_DIR={}", source.display());
}
