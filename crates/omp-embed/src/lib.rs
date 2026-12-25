//! Headless embedded SolidCraft CAD engine and parametric B-rep host facade.
//!
//! Licensed under MIT OR Apache-2.0. Uses SolidCraft's engine and document model (MIT OR Apache-2.0)
//! and the SolidCore NURBS/B-rep kernel (Apache-2.0; see `solidcore/LICENSE` and `solidcore/NOTICE`).
//! GUI editor hosting, icon sets, and theme helpers live in `solidcraft-embed-ui`.

pub mod assembly;
pub mod host;

pub use assembly::{AssemblySi, HoldSi, MotionLinkSi};
pub use host::{
    BatchReport, BodyMeasureSi, BodyTessSi, BodyTopologySi, CommandSpecInfo, CommandSummary, ComponentSummary, EdgeTopologySi, FaceTopologySi,
    FeatureSummary, JointSummarySi, M_TO_MM, MM_TO_M, MeasureSummarySi, OutlineSegSi, OutlineSi, ParamSummary,
    RouteFeatureSummarySi, SketchAreaSi, SolidCraftHost, WeldFeatureSummarySi,
    reorder_position,
};

pub use solidcraft_doc as doc;
pub use solidcraft_engine as engine;
pub use solidcraft_io as io;
pub use solidcraft_kernel as kernel;
