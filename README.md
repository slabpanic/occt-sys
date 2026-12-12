# occt-sys

This crate builds static libraries for the [OCCT 8.0.2 geometry kernel](https://github.com/Open-Cascade-SAS/OCCT/releases/tag/V8_0_2) and its data exchange toolkits. The crate version follows the pinned OCCT release. Consumers need a C++17 compiler and CMake.

## Build

Initialize the OCCT submodule after cloning or switching releases.

```sh
git submodule update --init --depth 1
cargo test
```

Cargo builds the Rust helper and checks the version of the bundled sources. To compile OCCT itself, add this crate to the consuming project's build dependencies. For sibling repositories, use the following entry in `Cargo.toml`.

```toml
[build-dependencies]
occt-sys = { path = "../occt-sys" }
```

Call the helper from the consumer's `build.rs`.

```rust
fn main() {
    occt_sys::build_occt();
    let root = occt_sys::occt_path();
    // Use root.join("include") and root.join("lib") in the consumer's build.
    println!("cargo:rustc-link-search=native={}", root.join("lib").display());
}
```

The consumer selects the OCCT libraries to link. Use bindings compatible with OCCT 8. A Cargo dependency on `occt-sys = "7.8.1"` will not select this major version through a source patch alone.

## Build configuration

The CMake configuration enables modeling and data exchange, with Draw, standalone visualization and application framework modules disabled. OCCT still builds individual toolkits needed by these modules' dependents. OCCT 8 uses its own module metadata and resources. The old OCCT 7 patch files are no longer used.

The installation directory includes the crate version to prevent reuse of headers and libraries from a previous release. Resolve it with `occt_path()` during the build.

## Origin

This standalone repository was split from [bschwind/opencascade-rs](https://github.com/bschwind/opencascade-rs/tree/3b6d77be7bf5bf4ab4694683eeecee7311231cd0/crates/occt-sys) using `git subtree split --prefix=crates/occt-sys`. The original authors and license are retained.
