// Modified in the solidcraft-embedded fork (2026): the application mark is replaced by a neutral placeholder.
//! Neutral placeholder icon renderer for embedded builds.

/// Render a transparent RGBA placeholder image of `size` by `size` pixels.
///
/// Returns an error unless `size` is in `1..=2048`.
pub fn rgba(size: usize) -> Result<Vec<u8>, String> {
    if !(1..=2048).contains(&size) {
        return Err("icon size must be 1..=2048".into());
    }
    Ok(vec![0u8; size * size * 4])
}
