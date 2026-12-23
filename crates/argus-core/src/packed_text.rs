//! Texts embedded compressed by `build-support/packed-text.rs`.

/// The text of a pack this build embedded. A broken pack reads as empty.
pub fn unpack(packed: &[u8]) -> String {
    miniz_oxide::inflate::decompress_to_vec_zlib(packed)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn packs_read_back_and_broken_ones_are_empty() {
        let packed = miniz_oxide::deflate::compress_to_vec_zlib("già — 进程".as_bytes(), 9);
        assert_eq!(super::unpack(&packed), "già — 进程");
        assert_eq!(super::unpack(&packed[..packed.len() / 2]), "");
    }
}
