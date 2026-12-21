//! Embedded SolidCraft CAD engine, parametric B-rep host, and egui UI ribbon / shortcuts facade.
//!
//! Licensed under MIT OR Apache-2.0, as the rest of the workspace. Uses SolidCraft's engine and document
//! model (MIT OR Apache-2.0), the SolidCore NURBS/B-rep kernel (Apache-2.0; see `solidcore/LICENSE` and
//! `solidcore/NOTICE`), and `solidcraft-ui-kit` components with original geometric icons (no brand assets).

pub mod assembly;
#[cfg(feature = "editor-ui")]
pub mod editor;
pub mod host;
pub mod icons;

pub use assembly::{AssemblySi, HoldSi, MotionLinkSi};
#[cfg(feature = "editor-ui")]
pub use editor::{EmbeddedCadEditor, EmbeddedSelection};
#[cfg(feature = "editor-ui")]
pub use solidcraft_ui_egui::HostWorkspace;
pub use host::{
    BatchReport, BodyMeasureSi, BodyTessSi, BodyTopologySi, CommandSpecInfo, CommandSummary, ComponentSummary, EdgeTopologySi, FaceTopologySi,
    FeatureSummary, JointSummarySi, M_TO_MM, MM_TO_M, MeasureSummarySi, OutlineSegSi, OutlineSi, ParamSummary,
    RouteFeatureSummarySi, SketchAreaSi, SolidCraftHost, WeldFeatureSummarySi,
    reorder_position,
};
pub use icons::{install_embed_look, register_host_icon};

/// Synchronize `solidcraft-theme` dark/light mode and ensure the clean-room icon/theme tables are installed.
pub fn sync_theme(is_dark: bool) {
    #[cfg(feature = "editor-ui")]
    solidcraft_look::install_tables();
    #[cfg(not(feature = "editor-ui"))]
    install_embed_look();
    solidcraft_theme::set_dark(is_dark);
}

pub use solidcraft_doc as doc;
pub use solidcraft_engine as engine;
pub use solidcraft_io as io;
pub use solidcraft_kernel as kernel;
pub use solidcraft_theme as theme;
pub use solidcraft_ui_kit as ui_kit;
