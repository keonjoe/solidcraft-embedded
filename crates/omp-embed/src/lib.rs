//! Embedded SolidCraft CAD engine, parametric B-rep host, and egui UI ribbon / shortcuts facade.
//!
//! Licensed under MIT OR Apache-2.0, as the rest of the workspace. Uses SolidCraft's engine and document
//! model (MIT OR Apache-2.0), the SolidCore NURBS/B-rep kernel (Apache-2.0; see `solidcore/LICENSE` and
//! `solidcore/NOTICE`), and `solidcraft-ui-kit` components with original geometric icons (no brand assets).

pub mod host;
pub mod icons;
pub mod ui;

pub use host::{
    BatchReport, BodyMeasureSi, BodyTessSi, BodyTopologySi, CommandSpecInfo, CommandSummary,
    ComponentSummary, EdgeTopologySi, FaceTopologySi, FeatureSummary, JointSummarySi, M_TO_MM,
    MM_TO_M, MeasureSummarySi, ParamSummary, RouteFeatureSummarySi, SolidCraftHost,
    WeldFeatureSummarySi, reorder_position,
};
pub use icons::install_embed_look;
pub use ui::{
    SelectionFilters, SolidCraftAction, SolidCraftRibbonState, ViewShortcut, draw_command_palette,
    draw_timeline_bar, draw_top_ribbon, draw_top_ribbon_with_lead, handle_shortcuts, sync_theme,
};

pub use solidcraft_doc as doc;
pub use solidcraft_engine as engine;
pub use solidcraft_io as io;
pub use solidcraft_kernel as kernel;
pub use solidcraft_theme as theme;
pub use solidcraft_ui_kit as ui_kit;
