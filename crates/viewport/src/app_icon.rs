//! Application icon of this build: a neutral placeholder, not the SolidCraft mark.
//! An application that embeds the crates brings its own icon.

/// Render a transparent icon as row-major, straight-alpha RGBA pixels.
///
/// Returns an error unless `size` is in `1..=2048`; the image is `size` pixels square.
pub fn rgba(size: usize) -> Result<Vec<u8>, String> {
    if !(1..=2048).contains(&size) {
        return Err("icon size must be 1..=2048".into());
    }
    Ok(vec![0u8; size * size * 4])
}
