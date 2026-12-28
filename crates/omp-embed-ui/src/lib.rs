//! Embedded SolidCraft egui editor host (`EmbeddedCadEditor`), geometric icon set, and theme bridge.
//!
//! Separated from headless `solidcraft-embed` so non-GUI crates (solvers, headless CLIs, bindings)
//! never depend on `egui`, `egui-wgpu`, `solidcraft-ui-kit`, `solidcraft-look`, or `solidcraft-ui-egui`.

pub mod editor;
pub mod icons;

pub use editor::{EmbeddedCadEditor, EmbeddedSelection};
pub use icons::{install_embed_look, register_host_icon};
pub use solidcraft_ui_egui::{HostSecondarySwitcher, HostWorkspace};

/// Synchronize `solidcraft-theme` dark/light mode and ensure the icon and look tables are installed.
pub fn sync_theme(is_dark: bool) {
    // First installation wins: this crate's icons go in before the look's other tables.
    icons::install_embed_look();
    solidcraft_look::install_tables();
    solidcraft_theme::set_dark(is_dark);
}

pub use solidcraft_theme as theme;
pub use solidcraft_ui_kit as ui_kit;
