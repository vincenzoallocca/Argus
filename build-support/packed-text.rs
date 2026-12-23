//! Embeds texts compressed: the interface reads one language's of them, and
//! only when it shows them (`argus_core::packed_text::unpack` reads them back).

use std::path::Path;

/// Writes `text` compressed to `name` in the build's output folder.
pub fn write(name: &str, text: &str) {
    let out = Path::new(&std::env::var_os("OUT_DIR").unwrap()).join(name);
    std::fs::write(
        out,
        miniz_oxide::deflate::compress_to_vec_zlib(text.as_bytes(), 9),
    )
    .unwrap();
}

/// Reads a text that goes into a pack, building again when it changes.
pub fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
