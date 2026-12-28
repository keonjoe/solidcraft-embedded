//! Embedded SolidCraft CAD session host (`SolidCraftHost`).
//!
//! Wraps a real [`solidcraft_engine::Session`] (backed by `solidcore` NURBS/B-rep kernel,
//! `solidcraft-sketch`, `solidcraft-doc`, and `solidcraft-io`) and exposes SI-unit (`m`, `m^2`,
//! `m^3`, `kg·m^2`) geometry, topology, parameters, joints, and file I/O for a host application.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use solidcraft_doc::Document;
use solidcraft_engine::{Session, command_specs};
use std::collections::{BTreeMap, BTreeSet};

/// Millimetres to metres (SolidCraft's length unit is `mm`; the facade uses `m`).
pub const MM_TO_M: f64 = 1.0e-3;
pub const M_TO_MM: f64 = 1.0e3;

/// Summary of one SolidCraft user/model parameter.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParamSummary {
    pub name: String,
    pub expression: String,
    /// A unit, or empty for a plain number.
    pub unit: String,
    pub value_mm: f64,
    pub value_si: f64,
    pub comment: String,
    /// Created by a dimension or a feature, not by the user.
    #[serde(default)]
    pub model: bool,
}

/// The variant name of a `Debug` value, without formatting its fields (formatting stops at the
/// first character that is not part of the name).
fn variant_name(v: &dyn std::fmt::Debug) -> String {
    use std::fmt::Write;
    struct Head {
        out: String,
    }
    impl Write for Head {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            for ch in s.chars() {
                if ch.is_alphanumeric() || ch == '_' {
                    self.out.push(ch);
                } else {
                    return Err(std::fmt::Error);
                }
            }
            Ok(())
        }
    }
    let mut head = Head { out: String::new() };
    let _ = write!(head, "{v:?}");
    head.out
}

/// Position `timeline.reorder` takes for a history step dropped in gap `slot` of the strip: the
/// gap counts the places before each feature, and the step leaves its own place first, so a drop
/// further along lands one earlier. Clamped to the last feature of a history of `len` steps.
pub fn reorder_position(from: usize, slot: usize, len: usize) -> usize {
    let pos = if slot > from { slot - 1 } else { slot };
    pos.min(len.saturating_sub(1))
}

/// Summary of one feature on the SolidCraft parametric timeline.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeatureSummary {
    pub index: usize,
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub suppressed: bool,
    pub rolled_back: bool,
    pub has_error: bool,
    /// Why the feature could not be built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// What the feature warns about although it was built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// Summary of one SolidCraft assembly component.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ComponentSummary {
    pub id: u64,
    pub name: String,
    pub parent: u64,
}

/// Summary of one SolidCraft assembly joint converted to SI units (`m` / `rad`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JointSummarySi {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub occ_a: u64,
    pub occ_b: u64,
    #[serde(default)]
    pub comp_a: u64,
    #[serde(default)]
    pub comp_b: u64,
    pub origin_m: [f64; 3],
    pub axis: [f64; 3],
    pub limits: Vec<Option<(f64, f64)>>,
    pub suppressed: bool,
    /// Which placement this is of the component that the joint sits in, from 0.
    #[serde(default)]
    pub copy: usize,
    /// The x direction of side A's frame: the slot of a pin-slot joint.
    #[serde(default)]
    pub axis_x: [f64; 3],
    /// The z direction of side B's frame.
    #[serde(default)]
    pub axis_b: [f64; 3],
    /// Where the joint stands (`m` / `rad`).
    #[serde(default)]
    pub values: Vec<f64>,
    /// The occurrences from the root down to the part on each side (empty: the root).
    #[serde(default)]
    pub path_a: Vec<u64>,
    #[serde(default)]
    pub path_b: Vec<u64>,
}

/// Summary of one SolidCraft `feature-weld` seam, fillet, butt, or spot weld converted to SI units (`m`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeldFeatureSummarySi {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub path_m: Vec<[f64; 3]>,
    pub normal: [f64; 3],
    pub size_m: f64,
    pub body_a: Option<String>,
    pub body_b: Option<String>,
}

/// Summary of one SolidCraft `feature-route` cable/hose route converted to SI units (`m`, `deg`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteFeatureSummarySi {
    pub id: u64,
    pub name: String,
    pub anchors_m: Vec<[f64; 3]>,
    pub diameter_m: f64,
    pub min_bend_radius_m: f64,
    pub length_m: f64,
    pub max_turn_deg: f64,
}

/// Summary of one SolidCraft registered command for ribbon / command palette / shortcuts.
#[derive(Clone, Debug)]
pub struct CommandSummary {
    pub id: &'static str,
    pub label: &'static str,
    pub tab: &'static str,
    pub panel: &'static str,
    pub icon: &'static str,
    pub shortcut: Option<&'static str>,
    /// One-line parameter documentation.
    pub params: &'static str,
    pub enabled: bool,
}

/// Serializable summary of one registered SolidCraft command for agent/catalog discovery.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CommandSpecInfo {
    pub id: String,
    pub label: String,
    pub tab: String,
    pub panel: String,
    pub params: String,
}

/// Topological and geometric summary of one B-rep face in SI units (`m`, `m^2`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FaceTopologySi {
    pub face_id: u32,
    pub body: String,
    pub surface_kind: String,
    pub area_m2: f64,
    pub centroid_m: [f64; 3],
    pub normal: [f64; 3],
    pub bbox_min_m: [f64; 3],
    pub bbox_max_m: [f64; 3],
    pub adj_faces: Vec<u32>,
}

/// Topological and geometric summary of one B-rep feature edge polyline in SI units (`m`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EdgeTopologySi {
    pub edge_id: u32,
    pub body: String,
    pub length_m: f64,
    pub start_m: [f64; 3],
    pub end_m: [f64; 3],
    pub midpoint_m: [f64; 3],
    pub bbox_min_m: [f64; 3],
    pub bbox_max_m: [f64; 3],
}

/// Per-body SI topology summary (faces + feature edges).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyTopologySi {
    pub body: String,
    pub faces: Vec<FaceTopologySi>,
    pub edges: Vec<EdgeTopologySi>,
}

/// Mass/geometry measurement of one body in SI units (`m`, `m^2`, `m^3`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyMeasureSi {
    pub name: String,
    pub is_closed: bool,
    pub volume_m3: f64,
    pub area_m2: f64,
    pub centroid_m: [f64; 3],
    pub bbox_min_m: [f64; 3],
    pub bbox_max_m: [f64; 3],
}

/// Aggregate SI measurement summary across all bodies in the active SolidCraft session.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeasureSummarySi {
    pub body_count: usize,
    pub closed_count: usize,
    pub total_volume_m3: f64,
    pub total_area_m2: f64,
    pub centroid_m: [f64; 3],
    pub bbox_min_m: [f64; 3],
    pub bbox_max_m: [f64; 3],
    pub bodies: Vec<BodyMeasureSi>,
}

/// Result report from transactional batch execution (`SolidCraftHost::execute_batch`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchReport {
    pub steps_executed: usize,
    pub rolled_back: bool,
    pub results: Vec<serde_json::Value>,
    pub measure: MeasureSummarySi,
    pub assertions_passed: usize,
}

const SKILL_MODELING: &str = include_str!("../../../skills/solidcraft-modeling/SKILL.md");
const SKILL_MODELING_REF: &str = include_str!("../../../skills/solidcraft-modeling/reference.md");
const SKILL_EDITING: &str = include_str!("../../../skills/solidcraft-editing/SKILL.md");
const SKILL_CHECKING: &str = include_str!("../../../skills/solidcraft-checking/SKILL.md");
const SKILL_MECHANISMS: &str = include_str!("../../../skills/solidcraft-mechanisms/SKILL.md");
const SKILL_MECHANISMS_REF: &str = include_str!("../../../skills/solidcraft-mechanisms/reference.md");
const SKILL_SHEETMETAL: &str = include_str!("../../../skills/solidcraft-sheetmetal/SKILL.md");
const SKILL_SHEETMETAL_REF: &str = include_str!("../../../skills/solidcraft-sheetmetal/reference.md");

/// Evaluated SolidCraft B-rep body converted to SI metres (`m`, `m^2`, `m^3`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyTessSi {
    pub name: String,
    pub feature_id: u64,
    #[serde(default)]
    pub component_id: u64,
    #[serde(default)]
    pub occurrence_id: u64,
    #[serde(default)]
    pub source_name: Option<String>,
    pub is_closed: bool,
    pub is_surface: bool,
    pub verts_m: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub tris: Vec<[u32; 3]>,
    pub tri_face: Vec<u32>,
    pub edges_m: Vec<Vec<[f64; 3]>>,
    pub volume_m3: f64,
    pub area_m2: f64,
    pub centroid_m: [f64; 3],
    pub bbox_min_m: [f64; 3],
    pub bbox_max_m: [f64; 3],
    pub faces_count: usize,
    pub edges_count: usize,
    pub vertices_count: usize,
    /// Unit-density (`rho = 1 kg/m^3`) inertia tensor about `centroid_m` in `[Ixx, Iyy, Izz, Ixy, Ixz, Iyz]`
    /// with negative product convention (`Ixy = -int x*y dV`). Multiply by density `[kg/m^3]` for `kg·m^2`.
    pub inertia_unit_m5: [f64; 6],
    /// Persistent SolidCraft B-rep face names indexed by face ID (from `solidcraft_doc::naming::face_names`).
    #[serde(default)]
    pub face_names: Vec<String>,
    /// The occurrences from the root down to the part this body belongs to (empty: the root).
    #[serde(default)]
    pub path: Vec<u64>,
    /// The design holds the body still: a grounded part, a body beside the parts, or the first body
    /// of a design that grounds nothing.
    #[serde(default)]
    pub grounded: bool,
}

/// One segment of a sketch outline in the sketch plane (metres). It starts where the previous one ends.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum OutlineSegSi {
    Line { to: [f64; 2] },
    /// The circular arc through `mid`.
    Arc { mid: [f64; 2], to: [f64; 2] },
    /// The cubic Bézier curve with controls `c1` and `c2`.
    Cubic { c1: [f64; 2], c2: [f64; 2], to: [f64; 2] },
}

/// A closed outline of a sketch (metres).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutlineSi {
    pub start: [f64; 2],
    pub segs: Vec<OutlineSegSi>,
}

/// The material area of a finished sketch: its outlines less their holes, by the even-odd rule (a closed curve inside
/// a hole is material again).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SketchAreaSi {
    pub feature_id: u64,
    pub name: String,
    pub origin_m: [f64; 3],
    pub x_dir: [f64; 3],
    pub y_dir: [f64; 3],
    /// `(outline, holes)` of every region.
    pub regions: Vec<(OutlineSi, Vec<OutlineSi>)>,
    /// A point inside each region (sketch coordinates in millimetres), to pick the same regions in a command.
    pub inside_mm: Vec<[f64; 2]>,
}

/// Embedded SolidCraft CAD session host.
pub struct SolidCraftHost {
    pub session: Session,
    pub last_error: Option<String>,
    pub last_output: Option<String>,
    /// Monotonic revision bumped by every command that changed the document, so host viewports
    /// invalidate caches. Read-only commands (inspection, queries) leave it alone.
    pub revision: u64,
}

impl Default for SolidCraftHost {
    fn default() -> Self {
        Self::new("Part1")
    }
}

impl SolidCraftHost {
    /// Create a fresh empty SolidCraft CAD session.
    pub fn new(name: &str) -> Self {
        solidcraft_engine_app::install();
        let mut doc = Document::new(name);
        doc.units = "mm".to_string();
        let mut session = Session::new(doc);
        session.model_focus = true;
        Self { session, last_error: None, last_output: None, revision: 1 }
    }

    /// Load a SolidCraft design from serialized JSON document text.
    pub fn from_design_json(json_str: &str) -> Result<Self, String> {
        solidcraft_engine_app::install();
        let doc: Document = serde_json::from_str(json_str).map_err(|e| format!("invalid design JSON: {e}"))?;
        let mut session = Session::new(doc);
        session.model_focus = true;
        session.model.evaluate(&session.doc);
        Ok(Self { session, last_error: None, last_output: Some("Loaded design file".into()), revision: 1 })
    }

    /// Serialize the current SolidCraft document to JSON.
    pub fn to_design_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self.session.doc.as_ref()).map_err(|e| format!("serialize design document: {e}"))
    }

    /// Alias for [`Self::to_design_json`], returning the full serialized SolidCraft document JSON.
    pub fn save_json(&self) -> Result<String, String> {
        self.to_design_json()
    }

    /// Execute any registered SolidCraft command (`solid.box`, `sketch.create`, `solid.extrude`, `joint.create`, …).
    pub fn execute(&mut self, cmd_id: &str, params: Value) -> Result<Value, String> {
        // Holding the document makes any write copy it, so a changed pointer means a changed document.
        let before = std::sync::Arc::clone(&self.session.doc);
        match self.session.execute(cmd_id, &params) {
            Ok(val) => {
                if !std::sync::Arc::ptr_eq(&before, &self.session.doc) {
                    self.revision = self.revision.wrapping_add(1);
                }
                self.last_error = None;
                self.last_output = Some(format!("{cmd_id}: ok"));
                Ok(val)
            }
            Err(err) => {
                let msg = err.to_string();
                self.last_error = Some(msg.clone());
                Err(msg)
            }
        }
    }

    pub fn undo(&mut self) -> Result<Value, String> {
        self.execute("edit.undo", json!({}))
    }

    pub fn redo(&mut self) -> Result<Value, String> {
        self.execute("edit.redo", json!({}))
    }

    pub fn can_undo(&self) -> bool {
        !self.session.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.session.redo.is_empty()
    }

    pub fn active_sketch(&self) -> Option<u64> {
        self.session.active_sketch
    }

    /// Add a user parameter (in `mm`, `deg`, or dimensionless).
    pub fn add_parameter(&mut self, name: &str, expression: &str, unit: &str, comment: &str) -> Result<Value, String> {
        self.execute(
            "parameters.add",
            json!({
                "name": name,
                "expression": expression,
                "unit": unit,
                "comment": comment,
            }),
        )
    }

    /// Update an existing parameter's expression and trigger incremental parametric rebuild.
    pub fn set_parameter(&mut self, name: &str, expression: &str) -> Result<Value, String> {
        self.execute(
            "parameters.change",
            json!({
                "name": name,
                "expression": expression,
            }),
        )
    }

    /// List all user parameters with both SolidCraft (`mm`/`deg`) and SI (`m`/`rad`) values.
    pub fn parameters(&self) -> Vec<ParamSummary> {
        parameters_from_session(&self.session)
    }

    /// The material areas of the sketches that close at least one region (metres).
    pub fn sketch_areas_si(&mut self) -> Vec<SketchAreaSi> {
        sketch_areas_si_from_session(&mut self.session)
    }

    /// List features on the parametric timeline.
    pub fn features(&self) -> Vec<FeatureSummary> {
        features_from_session(&self.session)
    }

    /// Roll the parametric history marker to `index` (`None` = roll to end).
    pub fn rollback_to(&mut self, index: Option<usize>) -> Result<Value, String> {
        match index {
            Some(i) => self.execute("timeline.rollback", json!({ "position": i })),
            None => self.execute("timeline.roll_to_end", json!({})),
        }
    }

    /// List assembly components in the SolidCraft document.
    pub fn components(&self) -> Vec<ComponentSummary> {
        components_from_session(&self.session)
    }

    /// List SolidCraft assembly joints converted to SI units (`m` / `rad`).
    pub fn joints_si(&self) -> Vec<JointSummarySi> {
        crate::assembly::joints_si(&self.session)
    }

    /// How the joints, grounded parts, sub-assemblies and motion links tie `bodies` together, which
    /// [`SolidCraftHost::bodies_si`] returned.
    pub fn assembly_si(&self, bodies: &[BodyTessSi]) -> crate::AssemblySi {
        crate::assembly::assembly_si(&self.session, bodies)
    }

    /// Extract SolidCraft `feature-weld` definitions (`fillet`, `butt`, `seam`, `spot`, ...) in SI units (`m`).
    ///
    /// Gracefully returns an empty `Vec` when the document defines no weld records.
    pub fn weld_features_si(&self) -> Vec<WeldFeatureSummarySi> {
        if self.session.doc.welds.is_empty() {
            return Vec::new();
        }
        let state = self.session.world_state().unwrap_or_else(|_| self.session.model.state());
        let parts: Vec<(&str, &solidcraft_kernel::Body)> = state.bodies.iter().map(|b| (b.name.as_str(), &b.body)).collect();

        let pick_coord = |pk: &solidcraft_doc::weld::WeldPick| -> Option<[f64; 3]> {
            pk.point.or(pk.edge).or(pk.face).filter(|p| p.iter().all(|v| v.is_finite()))
        };
        let to_m = |p: [f64; 3]| [p[0] * MM_TO_M, p[1] * MM_TO_M, p[2] * MM_TO_M];

        self.session
            .doc
            .welds
            .iter()
            .map(|w| {
                let mut bodies: Vec<String> = Vec::new();
                for picks in w.settings.picks.values() {
                    for pk in picks {
                        if let Some(ref bname) = pk.body
                            && !bodies.contains(bname)
                        {
                            bodies.push(bname.clone());
                        }
                    }
                }
                let body_a = bodies.first().cloned();
                let body_b = bodies.get(1).cloned();

                let size_mm = ["a", "z", "s", "w", "d", "h", "t", "l", "z1", "z2"]
                    .iter()
                    .find_map(|k| w.settings.size.get(*k).copied().filter(|v| v.is_finite() && *v > 0.0))
                    .unwrap_or(0.0);

                let mut path_m: Vec<[f64; 3]> = Vec::new();
                let mut normal = [0.0, 0.0, 1.0];

                if let Some(line_picks) = w.settings.picks.get("line") {
                    let pts: Vec<[f64; 3]> = line_picks.iter().filter_map(pick_coord).collect();
                    if pts.len() >= 2 {
                        path_m = pts.into_iter().map(to_m).collect();
                        if let Some(first) = line_picks.first()
                            && let (Some(bname), Some(idx), Some(pt)) = (&first.body, first.index, pick_coord(first))
                            && let Some((_, body)) = parts.iter().find(|(n, _)| *n == bname.as_str())
                            && let Ok(Some(nrm)) = body.face_normal_at(idx, pt.into())
                        {
                            normal = [nrm.x, nrm.y, nrm.z];
                        }
                    }
                }

                if path_m.is_empty()
                    && let Ok(Some(tie)) = solidcraft_doc::weld_symbol_place::weld_tie(&w.settings, &parts)
                {
                    normal = tie.side;
                    let d2 =
                        (tie.run[1][0] - tie.run[0][0]).powi(2) + (tie.run[1][1] - tie.run[0][1]).powi(2) + (tie.run[1][2] - tie.run[0][2]).powi(2);
                    if d2 > 1e-12 {
                        path_m = vec![to_m(tie.run[0]), to_m(tie.run[1])];
                    } else {
                        path_m = vec![to_m(tie.run[0])];
                    }
                }

                if path_m.is_empty() {
                    let pts: Vec<[f64; 3]> = w.settings.picks.values().flatten().filter_map(pick_coord).collect();
                    if !pts.is_empty() {
                        path_m = pts.into_iter().map(to_m).collect();
                    }
                }

                WeldFeatureSummarySi {
                    id: w.id,
                    name: w.name(),
                    kind: w.settings.weld_type.to_lowercase(),
                    path_m,
                    normal,
                    size_m: size_mm * MM_TO_M,
                    body_a,
                    body_b,
                }
            })
            .collect()
    }

    /// Extract SolidCraft `feature-route` cable/hose routes in SI units (`m`, `deg`).
    ///
    /// Gracefully returns an empty `Vec` when the document defines no cable routes.
    pub fn route_features_si(&self) -> Vec<RouteFeatureSummarySi> {
        if self.session.doc.cable_routes.is_empty() {
            return Vec::new();
        }
        self.session
            .doc
            .cable_routes
            .iter()
            .map(|r| {
                let mut anchors_m = Vec::with_capacity(r.anchors.len());
                let mut min_bend_mm = f64::INFINITY;
                for a in &r.anchors {
                    if let Some(rad) = a.radius
                        && rad.is_finite()
                        && rad > 0.0
                    {
                        min_bend_mm = min_bend_mm.min(rad);
                    }
                    let world_pt = if a.occurrence.is_empty() {
                        a.point
                    } else if let Ok(pl) = self.session.occurrence_placement(&a.occurrence) {
                        solidcraft_doc::apply_point(&pl.world, a.point)
                    } else {
                        a.point
                    };
                    anchors_m.push([world_pt.x * MM_TO_M, world_pt.y * MM_TO_M, world_pt.z * MM_TO_M]);
                }

                let mut chord_len_m = 0.0;
                for w in anchors_m.windows(2) {
                    let dx = w[1][0] - w[0][0];
                    let dy = w[1][1] - w[0][1];
                    let dz = w[1][2] - w[0][2];
                    chord_len_m += (dx * dx + dy * dy + dz * dz).sqrt();
                }
                let length_m = r
                    .lengths
                    .as_ref()
                    .filter(|ls| !ls.is_empty())
                    .map(|ls| {
                        let s: f64 = ls.iter().copied().filter(|v| v.is_finite() && *v > 0.0).sum();
                        if s > 0.0 { s * MM_TO_M } else { chord_len_m }
                    })
                    .unwrap_or(chord_len_m);

                let mut max_turn_deg = 0.0_f64;
                for w in anchors_m.windows(3) {
                    let a = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                    let b = [w[2][0] - w[1][0], w[2][1] - w[1][1], w[2][2] - w[1][2]];
                    let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
                    let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
                    if la > 1e-12 && lb > 1e-12 {
                        let cos_th = ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (la * lb)).clamp(-1.0, 1.0);
                        max_turn_deg = max_turn_deg.max(cos_th.acos().to_degrees());
                    }
                }

                RouteFeatureSummarySi {
                    id: r.id,
                    name: r.name.clone(),
                    anchors_m,
                    diameter_m: r.od.filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0) * MM_TO_M,
                    min_bend_radius_m: if min_bend_mm.is_finite() { min_bend_mm * MM_TO_M } else { 0.0 },
                    length_m,
                    max_turn_deg,
                }
            })
            .collect()
    }

    /// Evaluate and extract all visible solid/surface bodies in SI metres (`m`, `m^2`, `m^3`),
    /// placed into world coordinates via `world_state()` so component/occurrence transforms are applied.
    pub fn bodies_si(&mut self) -> Vec<BodyTessSi> {
        bodies_si_from_session(&mut self.session)
    }

    /// One registered command by id, with its live enabled status.
    pub fn command(&self, id: &str) -> Option<CommandSummary> {
        let s = solidcraft_engine::find_command(id)?;
        Some(CommandSummary {
            id: s.id,
            label: s.label,
            tab: s.tab,
            panel: s.panel,
            icon: s.icon,
            shortcut: s.shortcut,
            params: s.params,
            enabled: (s.enabled)(&self.session).is_ok(),
        })
    }

    /// Return all registered SolidCraft commands with live enabled status.
    pub fn commands(&self) -> Vec<CommandSummary> {
        command_specs()
            .into_iter()
            .filter(|s| s.planned.is_none())
            .map(|s| CommandSummary {
                id: s.id,
                label: s.label,
                tab: s.tab,
                panel: s.panel,
                icon: s.icon,
                shortcut: s.shortcut,
                params: s.params,
                enabled: (s.enabled)(&self.session).is_ok(),
            })
            .collect()
    }

    /// JSON Schema of a command's parameters, for commands that have a typed contract.
    pub fn command_input_schema(&self, id: &str) -> Option<Value> {
        let contract = solidcraft_engine::find_command(id)?.contract?;
        serde_json::to_value(contract.input_schema()).ok()
    }

    /// The parameters the session's current selection fills in for a command, when the selection
    /// is complete for it.
    pub fn command_selection_params(&self, id: &str) -> Option<Value> {
        solidcraft_engine::find_command(id)?.for_selection(&self.session)
    }

    /// Convenience helper: create a parametric box in SI metres `[lx, ly, lz]` centered at `center_m`.
    pub fn add_box_si(&mut self, length_m: f64, width_m: f64, height_m: f64, center_m: [f64; 3], operation: &str) -> Result<Value, String> {
        self.execute(
            "solid.box",
            json!({
                "length": length_m * M_TO_MM,
                "width": width_m * M_TO_MM,
                "height": height_m * M_TO_MM,
                "center": [center_m[0] * M_TO_MM, center_m[1] * M_TO_MM, center_m[2] * M_TO_MM],
                "operation": operation,
            }),
        )
    }

    /// Convenience helper: create a parametric cylinder centered at `center_m` in SI metres.
    pub fn add_cylinder_si(&mut self, radius_m: f64, height_m: f64, center_m: [f64; 3], operation: &str) -> Result<Value, String> {
        self.execute(
            "solid.cylinder",
            json!({
                "radius": radius_m * M_TO_MM,
                "height": height_m * M_TO_MM,
                "base": [
                    center_m[0] * M_TO_MM,
                    center_m[1] * M_TO_MM,
                    (center_m[2] - 0.5 * height_m) * M_TO_MM
                ],
                "operation": operation,
            }),
        )
    }

    /// Convenience helper: create a parametric sphere in SI metres.
    pub fn add_sphere_si(&mut self, radius_m: f64, center_m: [f64; 3], operation: &str) -> Result<Value, String> {
        self.execute(
            "solid.sphere",
            json!({
                "radius": radius_m * M_TO_MM,
                "center": [center_m[0] * M_TO_MM, center_m[1] * M_TO_MM, center_m[2] * M_TO_MM],
                "operation": operation,
            }),
        )
    }

    /// Export current SolidCraft design to STEP AP214/AP242 file.
    pub fn export_step(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.export_step", json!({ "path": path }))
    }

    /// Import a STEP file into the current SolidCraft session.
    pub fn import_step(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.insert_step", json!({ "path": path }))
    }

    /// Export current SolidCraft design to STL.
    pub fn export_stl(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.export_stl", json!({ "path": path }))
    }

    /// Export current SolidCraft design to 3MF.
    pub fn export_3mf(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.export_3mf", json!({ "path": path }))
    }

    /// Export current SolidCraft design to OBJ.
    pub fn export_obj(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.export_obj", json!({ "path": path }))
    }

    /// Export current SolidCraft assembly to URDF.
    pub fn export_urdf(&mut self, path: &str) -> Result<Value, String> {
        self.execute("file.export_urdf", json!({ "path": path }))
    }

    /// Query the registered SolidCraft command catalog, filtering case-insensitively across
    /// `id`, `label`, `tab`, `panel`, and `params` when `filter` is `Some`.
    pub fn command_catalog(&self, filter: Option<&str>) -> Vec<CommandSpecInfo> {
        let needle = filter.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
        command_specs()
            .into_iter()
            .filter(|s| s.planned.is_none())
            .filter(|s| match needle.as_deref() {
                None => true,
                Some(q) => {
                    s.id.to_ascii_lowercase().contains(q)
                        || s.label.to_ascii_lowercase().contains(q)
                        || s.tab.to_ascii_lowercase().contains(q)
                        || s.panel.to_ascii_lowercase().contains(q)
                        || s.params.to_ascii_lowercase().contains(q)
                }
            })
            .map(|s| CommandSpecInfo {
                id: s.id.to_string(),
                label: s.label.to_string(),
                tab: s.tab.to_string(),
                panel: s.panel.to_string(),
                params: s.params.to_string(),
            })
            .collect()
    }

    /// Return embedded SolidCraft modeling/editing/checking/mechanisms/sheetmetal skill docs.
    ///
    /// When `name` is `None`, returns `{ "skills": [...] }`.
    /// When `name` is `Some(n)`, matches short names (`"modeling"`) or full names
    /// (`"solidcraft-modeling"`), plus optional `"/skill"` or `"/reference"` suffixes, and returns
    /// `{ "name": n, "content": "..." }`.
    pub fn skill_reference(name: Option<&str>) -> Result<Value, String> {
        let Some(raw_name) = name.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(json!({
                "skills": [
                    {
                        "name": "modeling",
                        "full_name": "solidcraft-modeling",
                        "has_reference": true,
                        "bytes": SKILL_MODELING.len() + SKILL_MODELING_REF.len(),
                    },
                    {
                        "name": "editing",
                        "full_name": "solidcraft-editing",
                        "has_reference": false,
                        "bytes": SKILL_EDITING.len(),
                    },
                    {
                        "name": "checking",
                        "full_name": "solidcraft-checking",
                        "has_reference": false,
                        "bytes": SKILL_CHECKING.len(),
                    },
                    {
                        "name": "mechanisms",
                        "full_name": "solidcraft-mechanisms",
                        "has_reference": true,
                        "bytes": SKILL_MECHANISMS.len() + SKILL_MECHANISMS_REF.len(),
                    },
                    {
                        "name": "sheetmetal",
                        "full_name": "solidcraft-sheetmetal",
                        "has_reference": true,
                        "bytes": SKILL_SHEETMETAL.len() + SKILL_SHEETMETAL_REF.len(),
                    },
                ]
            }));
        };

        let lowered = raw_name.to_ascii_lowercase();
        let key = lowered.strip_prefix("solidcraft-").unwrap_or(&lowered);
        let content = match key {
            "modeling" => format!("{SKILL_MODELING}\n\n---\n\n{SKILL_MODELING_REF}"),
            "modeling/skill" | "modeling-skill" => SKILL_MODELING.to_string(),
            "modeling/reference" | "modeling-reference" => SKILL_MODELING_REF.to_string(),
            "editing" | "editing/skill" | "editing-skill" => SKILL_EDITING.to_string(),
            "checking" | "checking/skill" | "checking-skill" => SKILL_CHECKING.to_string(),
            "mechanisms" => format!("{SKILL_MECHANISMS}\n\n---\n\n{SKILL_MECHANISMS_REF}"),
            "mechanisms/skill" | "mechanisms-skill" => SKILL_MECHANISMS.to_string(),
            "mechanisms/reference" | "mechanisms-reference" => SKILL_MECHANISMS_REF.to_string(),
            "sheetmetal" | "sheet_metal" | "sheet-metal" => {
                format!("{SKILL_SHEETMETAL}\n\n---\n\n{SKILL_SHEETMETAL_REF}")
            }
            "sheetmetal/skill" | "sheetmetal-skill" => SKILL_SHEETMETAL.to_string(),
            "sheetmetal/reference" | "sheetmetal-reference" => SKILL_SHEETMETAL_REF.to_string(),
            _ => {
                return Err(format!("unknown skill '{raw_name}'; available: modeling, editing, checking, mechanisms, sheetmetal"));
            }
        };

        Ok(json!({
            "name": raw_name,
            "content": content,
        }))
    }

    /// Aggregate SI measurement summary across all evaluated bodies (`m`, `m^2`, `m^3`).
    pub fn measure_si(&mut self) -> MeasureSummarySi {
        let bodies = self.bodies_si();
        measure_from_bodies(&bodies)
    }

    /// Compute per-body SI face and feature-edge topology summaries, including surface
    /// classification (`"planar"` / `"cylindrical"` / `"curved"`) and face adjacency across
    /// shared triangle edges.
    pub fn topology_summary_si(&mut self) -> Vec<BodyTopologySi> {
        let bodies = self.bodies_si();
        topology_from_bodies(&bodies).into_iter().map(|b| b.summary).collect()
    }

    /// Run a semantic SI topology query over evaluated B-rep bodies.
    ///
    /// Supported `kind` values:
    /// `"top_face"`, `"bottom_face"`, `"largest_planar_face"`, `"coplanar_with"`,
    /// `"cylindrical_faces"`, `"edges_along_axis"`, `"nearest_face"`, `"nearest_edge"`.
    ///
    /// Optional parameters: `body`, `axis` (`"x"|"y"|"z"` or `[x,y,z]`), `point` (`[x,y,z]` in m),
    /// `normal` (`[x,y,z]`), `tol_m`, `r_min_m`, `r_max_m`.
    pub fn query_topology_si(&mut self, query: &Value) -> Result<Value, String> {
        let kind = query.get("kind").and_then(Value::as_str).ok_or_else(|| "topology query missing 'kind'".to_string())?;
        let bodies = self.bodies_si();
        let analyzed = topology_from_bodies(&bodies);

        let body_filter = query.get("body").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty());
        let selected_bodies: Vec<&AnalyzedBody> = if let Some(bname) = body_filter {
            let exact: Vec<&AnalyzedBody> = analyzed.iter().filter(|b| b.summary.body == bname).collect();
            if !exact.is_empty() {
                exact
            } else {
                let ci: Vec<&AnalyzedBody> = analyzed.iter().filter(|b| b.summary.body.eq_ignore_ascii_case(bname)).collect();
                if ci.is_empty() {
                    return Err(format!("topology query: body '{bname}' not found"));
                }
                ci
            }
        } else {
            analyzed.iter().collect()
        };

        let tol_opt = query.get("tol_m").and_then(Value::as_f64);
        let tol_m = tol_opt.unwrap_or(1.0e-4);

        match kind {
            "top_face" | "bottom_face" => {
                let axis = parse_axis_opt(query.get("axis"))?.unwrap_or([0.0, 0.0, 1.0]);
                let sign = if kind == "top_face" { 1.0 } else { -1.0 };
                let dir = [axis[0] * sign, axis[1] * sign, axis[2] * sign];

                let all_faces: Vec<&AnalyzedFace> = selected_bodies.iter().flat_map(|b| b.faces.iter()).collect();
                if all_faces.is_empty() {
                    return Err(format!("topology query '{kind}': no faces available"));
                }
                let aligned: Vec<&AnalyzedFace> = all_faces.iter().copied().filter(|f| dot3(f.topo.normal, dir) > 0.7).collect();
                let pool = if aligned.is_empty() { all_faces } else { aligned };
                let best = pool
                    .into_iter()
                    .max_by(|a, b| {
                        let pa = dot3(a.topo.centroid_m, dir);
                        let pb = dot3(b.topo.centroid_m, dir);
                        pa.total_cmp(&pb).then_with(|| a.topo.area_m2.total_cmp(&b.topo.area_m2))
                    })
                    .ok_or_else(|| format!("topology query '{kind}': no matching face"))?;
                Ok(face_match_json(kind, best))
            }
            "largest_planar_face" => {
                let req_normal = parse_vec3_opt(query.get("normal"))?.map(norm3);
                let signed = query.get("signed").and_then(Value::as_bool).unwrap_or(false);
                let best = selected_bodies
                    .iter()
                    .flat_map(|b| b.faces.iter())
                    .filter(|f| f.topo.surface_kind == "planar")
                    .filter(|f| match req_normal {
                        None => true,
                        Some(n) => {
                            let d = dot3(f.topo.normal, n);
                            if signed { d >= 0.98 } else { d.abs() >= 0.98 }
                        }
                    })
                    .max_by(|a, b| a.topo.area_m2.total_cmp(&b.topo.area_m2))
                    .ok_or_else(|| "topology query 'largest_planar_face': no planar face found".to_string())?;
                Ok(face_match_json(kind, best))
            }
            "coplanar_with" => {
                let point = parse_vec3_opt(query.get("point"))?
                    .ok_or_else(|| "topology query 'coplanar_with' requires 'point' ([x,y,z] in m)".to_string())?;
                let normal = match parse_vec3_opt(query.get("normal"))? {
                    Some(n) => norm3(n),
                    None => {
                        parse_axis_opt(query.get("axis"))?.ok_or_else(|| "topology query 'coplanar_with' requires 'normal' or 'axis'".to_string())?
                    }
                };
                let mut matches: Vec<&AnalyzedFace> = selected_bodies
                    .iter()
                    .flat_map(|b| b.faces.iter())
                    .filter(|f| {
                        f.topo.surface_kind == "planar"
                            && dot3(f.topo.normal, normal).abs() >= 0.995
                            && dot3(sub3(f.topo.centroid_m, point), normal).abs() <= tol_m
                    })
                    .collect();
                matches.sort_by(|a, b| b.topo.area_m2.total_cmp(&a.topo.area_m2));
                Ok(faces_list_json(kind, &matches))
            }
            "cylindrical_faces" => {
                let r_min = query.get("r_min_m").and_then(Value::as_f64);
                let r_max = query.get("r_max_m").and_then(Value::as_f64);
                let req_axis = parse_axis_opt(query.get("axis"))?;
                let mut matches: Vec<&AnalyzedFace> = selected_bodies
                    .iter()
                    .flat_map(|b| b.faces.iter())
                    .filter(|f| f.topo.surface_kind == "cylindrical")
                    .filter(|f| match f.cylinder {
                        Some(cyl) => {
                            let ok_min = r_min.is_none_or(|mn| cyl.radius_m >= mn - tol_m);
                            let ok_max = r_max.is_none_or(|mx| cyl.radius_m <= mx + tol_m);
                            let ok_ax = req_axis.is_none_or(|ax| dot3(cyl.axis, ax).abs() >= 0.98);
                            ok_min && ok_max && ok_ax
                        }
                        None => false,
                    })
                    .collect();
                matches.sort_by(|a, b| b.topo.area_m2.total_cmp(&a.topo.area_m2));
                Ok(faces_list_json(kind, &matches))
            }
            "edges_along_axis" => {
                let axis = parse_axis_opt(query.get("axis"))?.unwrap_or([0.0, 0.0, 1.0]);
                let ref_point = parse_vec3_opt(query.get("point"))?;
                let mut matches: Vec<&EdgeTopologySi> = selected_bodies
                    .iter()
                    .flat_map(|b| b.summary.edges.iter())
                    .filter(|e| {
                        let chord = sub3(e.end_m, e.start_m);
                        let clen = len3(chord);
                        if clen <= 1.0e-9 || clen < 0.98 * e.length_m {
                            return false;
                        }
                        let dir = scale3(chord, 1.0 / clen);
                        if dot3(dir, axis).abs() < 0.98 {
                            return false;
                        }
                        if let Some(pt) = ref_point {
                            let rel = sub3(e.midpoint_m, pt);
                            let proj = dot3(rel, axis);
                            let perp = sub3(rel, scale3(axis, proj));
                            len3(perp) <= tol_m
                        } else {
                            true
                        }
                    })
                    .collect();
                matches.sort_by(|a, b| b.length_m.total_cmp(&a.length_m));
                let edges_json: Vec<Value> = matches
                    .iter()
                    .map(|e| {
                        json!({
                            "edge_id": e.edge_id,
                            "body": e.body,
                            "length_m": e.length_m,
                            "start_m": e.start_m,
                            "end_m": e.end_m,
                            "midpoint_m": e.midpoint_m,
                            "midpoint_mm": scale3(e.midpoint_m, M_TO_MM),
                            "bbox_min_m": e.bbox_min_m,
                            "bbox_max_m": e.bbox_max_m,
                        })
                    })
                    .collect();
                let midpoints_mm: Vec<[f64; 3]> = matches.iter().map(|e| scale3(e.midpoint_m, M_TO_MM)).collect();
                Ok(json!({
                    "kind": kind,
                    "match_type": "edges",
                    "count": matches.len(),
                    "edges": edges_json,
                    "midpoints_mm": midpoints_mm,
                }))
            }
            "nearest_face" => {
                let point =
                    parse_vec3_opt(query.get("point"))?.ok_or_else(|| "topology query 'nearest_face' requires 'point' ([x,y,z] in m)".to_string())?;
                let mut best: Option<(&AnalyzedFace, f64, f64)> = None;
                for b in &selected_bodies {
                    for f in &b.faces {
                        let d_tri = f.tris.iter().map(|&[a, b, c]| point_to_triangle_dist(point, a, b, c)).fold(f64::INFINITY, f64::min);
                        let d_cen = len3(sub3(f.topo.centroid_m, point));
                        let d = if d_tri.is_finite() { d_tri } else { d_cen };
                        let better = match best {
                            None => true,
                            Some((_, bd, bc)) => d < bd - 1.0e-12 || ((d - bd).abs() <= 1.0e-12 && d_cen < bc),
                        };
                        if better {
                            best = Some((f, d, d_cen));
                        }
                    }
                }
                let (face, dist_m, _) = best.ok_or_else(|| "topology query 'nearest_face': no faces available".to_string())?;
                if let Some(lim) = tol_opt
                    && dist_m > lim
                {
                    return Err(format!("topology query 'nearest_face': nearest face is {dist_m:.6} m away (> tol_m {lim:.6} m)"));
                }
                let mut out = face_match_json(kind, face);
                if let Some(obj) = out.as_object_mut() {
                    obj.insert("distance_m".to_string(), json!(dist_m));
                }
                Ok(out)
            }
            "nearest_edge" => {
                let point =
                    parse_vec3_opt(query.get("point"))?.ok_or_else(|| "topology query 'nearest_edge' requires 'point' ([x,y,z] in m)".to_string())?;
                let mut best: Option<(&EdgeTopologySi, f64, f64)> = None;
                for b in &selected_bodies {
                    for (idx, e) in b.summary.edges.iter().enumerate() {
                        let d_seg = b
                            .edge_polylines
                            .get(idx)
                            .map(|poly| point_to_polyline_dist(point, poly))
                            .unwrap_or_else(|| len3(sub3(e.midpoint_m, point)));
                        let d_mid = len3(sub3(e.midpoint_m, point));
                        let better = match best {
                            None => true,
                            Some((_, bd, bm)) => d_seg < bd - 1.0e-12 || ((d_seg - bd).abs() <= 1.0e-12 && d_mid < bm),
                        };
                        if better {
                            best = Some((e, d_seg, d_mid));
                        }
                    }
                }
                let (edge, dist_m, _) = best.ok_or_else(|| "topology query 'nearest_edge': no edges available".to_string())?;
                if let Some(lim) = tol_opt
                    && dist_m > lim
                {
                    return Err(format!("topology query 'nearest_edge': nearest edge is {dist_m:.6} m away (> tol_m {lim:.6} m)"));
                }
                Ok(json!({
                    "kind": kind,
                    "match_type": "edge",
                    "edge": edge,
                    "edge_id": edge.edge_id,
                    "body": edge.body,
                    "length_m": edge.length_m,
                    "start_m": edge.start_m,
                    "end_m": edge.end_m,
                    "midpoint_m": edge.midpoint_m,
                    "midpoint_mm": scale3(edge.midpoint_m, M_TO_MM),
                    "distance_m": dist_m,
                }))
            }
            other => Err(format!(
                "unknown topology query kind '{other}'; valid: top_face, bottom_face, largest_planar_face, coplanar_with, cylindrical_faces, edges_along_axis, nearest_face, nearest_edge"
            )),
        }
    }

    /// Execute a code-first transactional batch of SolidCraft commands with variables (`vars`),
    /// `{{var}}` / arithmetic templating, `repeat` loops, live `$select` semantic topology
    /// substitution, post-batch SI `assertions`, and automatic rollback on error.
    pub fn execute_batch(&mut self, batch_json: &Value) -> Result<BatchReport, String> {
        let rollback_on_error = batch_json.get("rollback_on_error").and_then(Value::as_bool).unwrap_or(true);
        let dry_run = batch_json.get("dry_run").and_then(Value::as_bool).unwrap_or(false);

        let steps = batch_json.get("steps").and_then(Value::as_array).ok_or_else(|| "batch missing 'steps' array".to_string())?;

        let snapshot_json = self.save_json()?;
        let snapshot_revision = self.revision;

        let outcome: Result<BatchReport, String> = (|| {
            let mut vars: BTreeMap<String, Value> = BTreeMap::new();
            if let Some(vobj) = batch_json.get("vars").and_then(Value::as_object) {
                for (k, v) in vobj {
                    let resolved = resolve_batch_value(self, v, &vars)?;
                    vars.insert(k.clone(), resolved);
                }
            }

            let mut results: Vec<Value> = Vec::new();
            let mut steps_executed: usize = 0;
            execute_batch_steps(self, steps, &mut vars, &mut results, &mut steps_executed)?;

            let measure = self.measure_si();
            let mut assertions_passed: usize = 0;
            if let Some(assertions) = batch_json.get("assertions").and_then(Value::as_array) {
                for (idx, a) in assertions.iter().enumerate() {
                    let resolved_a = resolve_batch_value(self, a, &vars)?;
                    check_batch_assertion(idx, &resolved_a, &measure)?;
                    assertions_passed += 1;
                }
            }

            Ok(BatchReport { steps_executed, rolled_back: dry_run, results, measure, assertions_passed })
        })();

        match outcome {
            Ok(report) => {
                if dry_run && let Ok(restored) = SolidCraftHost::from_design_json(&snapshot_json) {
                    self.session = restored.session;
                    self.revision = snapshot_revision;
                }
                Ok(report)
            }
            Err(err) => {
                if rollback_on_error {
                    if let Ok(restored) = SolidCraftHost::from_design_json(&snapshot_json) {
                        self.session = restored.session;
                        self.revision = snapshot_revision;
                    }
                    self.last_error = Some(err.clone());
                    Err(format!("{err} (rolled back)"))
                } else {
                    self.last_error = Some(err.clone());
                    Err(err)
                }
            }
        }
    }
}

fn bbox_of_verts(verts: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    if verts.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    let mut mn = [f64::INFINITY; 3];
    let mut mx = [f64::NEG_INFINITY; 3];
    for v in verts {
        for k in 0..3 {
            mn[k] = mn[k].min(v[k]);
            mx[k] = mx[k].max(v[k]);
        }
    }
    (mn, mx)
}

/// Exact divergence-theorem mass & inertia integration over a closed triangle mesh at unit density.
/// Returns `(volume, area, centroid, [Ixx, Iyy, Izz, Ixy, Ixz, Iyz])` about `ref_centroid`.
fn triangle_mass_properties_unit_density(verts: &[[f64; 3]], tris: &[[u32; 3]], ref_centroid: [f64; 3]) -> (f64, f64, [f64; 3], [f64; 6]) {
    let mut vol6 = 0.0;
    let mut area = 0.0;
    let mut com = [0.0; 3];
    // Canonical tetrahedron covariance integral sum over shifted vertices about ref_centroid.
    let mut c_xx = 0.0;
    let mut c_yy = 0.0;
    let mut c_zz = 0.0;
    let mut c_xy = 0.0;
    let mut c_xz = 0.0;
    let mut c_yz = 0.0;

    for t in tris {
        let (Some(&a), Some(&b), Some(&c)) = (verts.get(t[0] as usize), verts.get(t[1] as usize), verts.get(t[2] as usize)) else {
            continue;
        };
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [ab[1] * ac[2] - ab[2] * ac[1], ab[2] * ac[0] - ab[0] * ac[2], ab[0] * ac[1] - ab[1] * ac[0]];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();

        // Shift by ref_centroid for numerical precision on bodies far from origin.
        let p0 = [a[0] - ref_centroid[0], a[1] - ref_centroid[1], a[2] - ref_centroid[2]];
        let p1 = [b[0] - ref_centroid[0], b[1] - ref_centroid[1], b[2] - ref_centroid[2]];
        let p2 = [c[0] - ref_centroid[0], c[1] - ref_centroid[1], c[2] - ref_centroid[2]];

        let det = p0[0] * (p1[1] * p2[2] - p1[2] * p2[1]) - p0[1] * (p1[0] * p2[2] - p1[2] * p2[0]) + p0[2] * (p1[0] * p2[1] - p1[1] * p2[0]);
        vol6 += det;
        for k in 0..3 {
            com[k] += det * (p0[k] + p1[k] + p2[k]);
        }
        // For tetrahedron (0, p0, p1, p2) with det = 6*V:
        // int x_i x_j dV = (det / 120) * (2*(p0i*p0j + p1i*p1j + p2i*p2j) + (p0i*p1j+p1i*p0j) + (p0i*p2j+p2i*p0j) + (p1i*p2j+p2i*p1j))
        let cov = |i: usize, j: usize| -> f64 {
            det / 120.0
                * (2.0 * (p0[i] * p0[j] + p1[i] * p1[j] + p2[i] * p2[j])
                    + (p0[i] * p1[j] + p1[i] * p0[j])
                    + (p0[i] * p2[j] + p2[i] * p0[j])
                    + (p1[i] * p2[j] + p2[i] * p1[j]))
        };
        c_xx += cov(0, 0);
        c_yy += cov(1, 1);
        c_zz += cov(2, 2);
        c_xy += cov(0, 1);
        c_xz += cov(0, 2);
        c_yz += cov(1, 2);
    }

    let vol = (vol6 / 6.0).abs();
    let sign = if vol6 < 0.0 { -1.0 } else { 1.0 };
    let (centroid, inertia) = if vol > 1e-18 {
        let dc = [com[0] / (4.0 * vol6), com[1] / (4.0 * vol6), com[2] / (4.0 * vol6)];
        let actual_com = [ref_centroid[0] + dc[0], ref_centroid[1] + dc[1], ref_centroid[2] + dc[2]];
        // Parallel-axis shift to exact triangle centroid if ref_centroid differed slightly.
        let sxx = (sign * c_xx - vol * dc[0] * dc[0]).max(0.0);
        let syy = (sign * c_yy - vol * dc[1] * dc[1]).max(0.0);
        let szz = (sign * c_zz - vol * dc[2] * dc[2]).max(0.0);
        let sxy = sign * c_xy - vol * dc[0] * dc[1];
        let sxz = sign * c_xz - vol * dc[0] * dc[2];
        let syz = sign * c_yz - vol * dc[1] * dc[2];
        // Ixx = int (y^2 + z^2) dV, Ixy = -int x*y dV
        (actual_com, [syy + szz, sxx + szz, sxx + syy, -sxy, -sxz, -syz])
    } else {
        (ref_centroid, [0.0; 6])
    };
    (vol, area, centroid, inertia)
}

#[inline]
fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[inline]
fn len3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

#[inline]
fn norm3(a: [f64; 3]) -> [f64; 3] {
    let l = len3(a);
    if l > 1.0e-15 { scale3(a, 1.0 / l) } else { [0.0, 0.0, 1.0] }
}

fn measure_from_bodies(bodies: &[BodyTessSi]) -> MeasureSummarySi {
    let mut closed_count = 0usize;
    let mut total_volume_m3 = 0.0;
    let mut total_area_m2 = 0.0;
    let mut vol_com_num = [0.0; 3];
    let mut area_com_num = [0.0; 3];
    let mut bbox_min_m = [f64::INFINITY; 3];
    let mut bbox_max_m = [f64::NEG_INFINITY; 3];
    let mut has_bbox = false;

    let mut out_bodies = Vec::with_capacity(bodies.len());
    for b in bodies {
        if b.is_closed {
            closed_count += 1;
        }
        total_volume_m3 += b.volume_m3;
        total_area_m2 += b.area_m2;
        for k in 0..3 {
            vol_com_num[k] += b.volume_m3 * b.centroid_m[k];
            area_com_num[k] += b.area_m2 * b.centroid_m[k];
        }
        if !b.verts_m.is_empty() || b.bbox_min_m != [0.0; 3] || b.bbox_max_m != [0.0; 3] {
            has_bbox = true;
            for k in 0..3 {
                bbox_min_m[k] = bbox_min_m[k].min(b.bbox_min_m[k]);
                bbox_max_m[k] = bbox_max_m[k].max(b.bbox_max_m[k]);
            }
        }
        out_bodies.push(BodyMeasureSi {
            name: b.name.clone(),
            is_closed: b.is_closed,
            volume_m3: b.volume_m3,
            area_m2: b.area_m2,
            centroid_m: b.centroid_m,
            bbox_min_m: b.bbox_min_m,
            bbox_max_m: b.bbox_max_m,
        });
    }

    let centroid_m = if total_volume_m3 > 1.0e-18 {
        scale3(vol_com_num, 1.0 / total_volume_m3)
    } else if total_area_m2 > 1.0e-18 {
        scale3(area_com_num, 1.0 / total_area_m2)
    } else {
        [0.0; 3]
    };

    if !has_bbox {
        bbox_min_m = [0.0; 3];
        bbox_max_m = [0.0; 3];
    }

    MeasureSummarySi {
        body_count: bodies.len(),
        closed_count,
        total_volume_m3,
        total_area_m2,
        centroid_m,
        bbox_min_m,
        bbox_max_m,
        bodies: out_bodies,
    }
}

#[derive(Clone, Copy, Debug)]
struct CylinderFit {
    radius_m: f64,
    axis: [f64; 3],
    center_m: [f64; 3],
}

#[derive(Clone, Debug)]
struct AnalyzedFace {
    topo: FaceTopologySi,
    cylinder: Option<CylinderFit>,
    tris: Vec<[[f64; 3]; 3]>,
}

#[derive(Clone, Debug)]
struct AnalyzedBody {
    summary: BodyTopologySi,
    faces: Vec<AnalyzedFace>,
    edge_polylines: Vec<Vec<[f64; 3]>>,
}

/// Quantized 3D position key (1 micrometre grid in SI metres) so adjacent faces with duplicated
/// sharp-edge vertices are still detected as sharing a topological edge.
fn quant_pos(p: [f64; 3]) -> (i64, i64, i64) {
    ((p[0] * 1.0e6).round() as i64, (p[1] * 1.0e6).round() as i64, (p[2] * 1.0e6).round() as i64)
}

/// Symmetric 3x3 Jacobi eigensolver returning `(eigenvalues_asc, eigenvectors_cols)`.
fn symmetric_eigen_3x3(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..24 {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = a[0][1].abs();
        if a[0][2].abs() > max_off {
            p = 0;
            q = 2;
            max_off = a[0][2].abs();
        }
        if a[1][2].abs() > max_off {
            p = 1;
            q = 2;
            max_off = a[1][2].abs();
        }
        if max_off < 1.0e-15 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 { 1.0 / (tau + (1.0 + tau * tau).sqrt()) } else { -1.0 / (-tau + (1.0 + tau * tau).sqrt()) };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;

        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        for r in 0..3 {
            if r != p && r != q {
                let arp = a[r][p];
                let arq = a[r][q];
                a[r][p] = c * arp - s * arq;
                a[p][r] = a[r][p];
                a[r][q] = s * arp + c * arq;
                a[q][r] = a[r][q];
            }
        }
        for row in &mut v {
            let vrp = row[p];
            let vrq = row[q];
            row[p] = c * vrp - s * vrq;
            row[q] = s * vrp + c * vrq;
        }
    }

    let mut pairs = [(a[0][0], [v[0][0], v[1][0], v[2][0]]), (a[1][1], [v[0][1], v[1][1], v[2][1]]), (a[2][2], [v[0][2], v[1][2], v[2][2]])];
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    ([pairs[0].0, pairs[1].0, pairs[2].0], [norm3(pairs[0].1), norm3(pairs[1].1), norm3(pairs[2].1)])
}

/// Classify a face's surface geometry as `"planar"`, `"cylindrical"`, or `"curved"`.
/// For cylindrical faces, fits the axis (smallest eigenvector of the area-weighted normal
/// covariance matrix), 2D circle center via closed-form normal-offset least squares, and exact
/// vertex-averaged radius in SI metres.
fn classify_face_surface(
    samples: &[(f64, [f64; 3], [f64; 3])],
    face_verts: &[[f64; 3]],
    area_m2: f64,
    normal_num_len: f64,
    centroid_m: [f64; 3],
    mean_normal: [f64; 3],
    bbox_diag: f64,
) -> (String, Option<CylinderFit>) {
    if samples.is_empty() || area_m2 <= 1.0e-18 {
        return ("planar".to_string(), None);
    }

    // 1. Planar check: aligned normals + bounded perpendicular distance to mean plane.
    if normal_num_len >= 0.99 * area_m2 {
        let mut all_aligned = true;
        for &(a, n, _) in samples {
            if a > 1.0e-15 && dot3(n, mean_normal) < 0.999 {
                all_aligned = false;
                break;
            }
        }
        if all_aligned {
            let max_dev = face_verts.iter().map(|&v| dot3(sub3(v, centroid_m), mean_normal).abs()).fold(0.0_f64, f64::max);
            if max_dev <= 1.0e-3 * bbox_diag.max(1.0e-6) + 1.0e-6 {
                return ("planar".to_string(), None);
            }
        }
    }

    // 2. Cylindrical check: normals all lie in a plane perpendicular to cylinder axis `e0`.
    if samples.len() >= 3 {
        let mut cov = [[0.0; 3]; 3];
        for &(a, n, _) in samples {
            let w = a / area_m2;
            for r in 0..3 {
                for c in 0..3 {
                    cov[r][c] += w * n[r] * n[c];
                }
            }
        }
        let (evals, evecs) = symmetric_eigen_3x3(cov);
        let l0 = evals[0].max(0.0);
        let l1 = evals[1].max(0.0);
        let l2 = evals[2].max(0.0);

        if l2 > 1.0e-12 && l0 < 1.5e-3 * l2 && l1 > 1.0e-4 * l2 {
            let axis = evecs[0];
            let e1 = evecs[1];
            let e2 = evecs[2];

            let mut mean_u = 0.0;
            let mut mean_v = 0.0;
            let mut mean_nu = 0.0;
            let mut mean_nv = 0.0;
            for &(a, n, c) in samples {
                let w = a / area_m2;
                mean_u += w * dot3(c, e1);
                mean_v += w * dot3(c, e2);
                mean_nu += w * dot3(n, e1);
                mean_nv += w * dot3(n, e2);
            }

            let mut num = 0.0;
            let mut den = 0.0;
            for &(a, n, c) in samples {
                let w = a / area_m2;
                let du = dot3(c, e1) - mean_u;
                let dv = dot3(c, e2) - mean_v;
                let dnu = dot3(n, e1) - mean_nu;
                let dnv = dot3(n, e2) - mean_nv;
                num += w * (du * dnu + dv * dnv);
                den += w * (dnu * dnu + dnv * dnv);
            }

            if den > 1.0e-8 {
                let r_signed = num / den;
                let cu = mean_u - r_signed * mean_nu;
                let cv = mean_v - r_signed * mean_nv;

                // Evaluate radius directly on face vertices (exact on cylinder surface, no chord bias).
                if !face_verts.is_empty() {
                    let mut r_sum = 0.0;
                    for &v in face_verts {
                        let du = dot3(v, e1) - cu;
                        let dv = dot3(v, e2) - cv;
                        r_sum += (du * du + dv * dv).sqrt();
                    }
                    let r_mean = r_sum / face_verts.len() as f64;
                    if r_mean > 1.0e-7 {
                        let mut err2 = 0.0;
                        for &v in face_verts {
                            let du = dot3(v, e1) - cu;
                            let dv = dot3(v, e2) - cv;
                            let dr = (du * du + dv * dv).sqrt() - r_mean;
                            err2 += dr * dr;
                        }
                        let rms = (err2 / face_verts.len() as f64).sqrt();
                        if rms <= 0.03 * r_mean + 1.0e-5 {
                            let z_ax = dot3(centroid_m, axis);
                            let center_m = add3(add3(scale3(axis, z_ax), scale3(e1, cu)), scale3(e2, cv));
                            return ("cylindrical".to_string(), Some(CylinderFit { radius_m: r_mean, axis, center_m }));
                        }
                    }
                }
            }
        }
    }

    ("curved".to_string(), None)
}

fn topology_from_bodies(bodies: &[BodyTessSi]) -> Vec<AnalyzedBody> {
    let mut out = Vec::with_capacity(bodies.len());

    for body in bodies {
        let mut face_tris: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        let mut edge_faces: BTreeMap<((i64, i64, i64), (i64, i64, i64)), BTreeSet<u32>> = BTreeMap::new();
        let has_face_ids = body.tri_face.len() == body.tris.len();

        for (ti, t) in body.tris.iter().enumerate() {
            let fid = if has_face_ids { body.tri_face[ti] } else { 0 };
            face_tris.entry(fid).or_default().push(ti);

            let (Some(&a), Some(&b), Some(&c)) = (body.verts_m.get(t[0] as usize), body.verts_m.get(t[1] as usize), body.verts_m.get(t[2] as usize))
            else {
                continue;
            };
            let q = [quant_pos(a), quant_pos(b), quant_pos(c)];
            for &(u, v) in &[(q[0], q[1]), (q[1], q[2]), (q[2], q[0])] {
                if u != v {
                    let key = if u < v { (u, v) } else { (v, u) };
                    edge_faces.entry(key).or_default().insert(fid);
                }
            }
        }

        let mut adj_map: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        for fset in edge_faces.values() {
            if fset.len() >= 2 {
                let flist: Vec<u32> = fset.iter().copied().collect();
                for i in 0..flist.len() {
                    for j in (i + 1)..flist.len() {
                        adj_map.entry(flist[i]).or_default().insert(flist[j]);
                        adj_map.entry(flist[j]).or_default().insert(flist[i]);
                    }
                }
            }
        }

        let mut analyzed_faces = Vec::with_capacity(face_tris.len());
        let mut face_summaries = Vec::with_capacity(face_tris.len());

        for (fid, tlist) in face_tris {
            let mut area_m2 = 0.0;
            let mut centroid_num = [0.0; 3];
            let mut normal_num = [0.0; 3];
            let mut bmin = [f64::INFINITY; 3];
            let mut bmax = [f64::NEG_INFINITY; 3];
            let mut samples: Vec<(f64, [f64; 3], [f64; 3])> = Vec::with_capacity(tlist.len());
            let mut face_verts: Vec<[f64; 3]> = Vec::with_capacity(tlist.len() * 3);
            let mut tris_pts: Vec<[[f64; 3]; 3]> = Vec::with_capacity(tlist.len());

            for ti in tlist {
                let t = body.tris[ti];
                let (Some(&a), Some(&b), Some(&c)) =
                    (body.verts_m.get(t[0] as usize), body.verts_m.get(t[1] as usize), body.verts_m.get(t[2] as usize))
                else {
                    continue;
                };
                tris_pts.push([a, b, c]);
                for &v in &[a, b, c] {
                    face_verts.push(v);
                    for k in 0..3 {
                        bmin[k] = bmin[k].min(v[k]);
                        bmax[k] = bmax[k].max(v[k]);
                    }
                }
                let cr = cross3(sub3(b, a), sub3(c, a));
                let cr_len = len3(cr);
                let tri_area = 0.5 * cr_len;
                let tc = scale3(add3(add3(a, b), c), 1.0 / 3.0);
                area_m2 += tri_area;
                centroid_num = add3(centroid_num, scale3(tc, tri_area));
                normal_num = add3(normal_num, scale3(cr, 0.5));
                if cr_len > 1.0e-18 {
                    samples.push((tri_area, scale3(cr, 1.0 / cr_len), tc));
                }
            }

            if !bmin[0].is_finite() {
                bmin = [0.0; 3];
                bmax = [0.0; 3];
            }
            let centroid_m = if area_m2 > 1.0e-18 { scale3(centroid_num, 1.0 / area_m2) } else { scale3(add3(bmin, bmax), 0.5) };
            let normal_num_len = len3(normal_num);
            let normal = if normal_num_len > 1.0e-15 {
                scale3(normal_num, 1.0 / normal_num_len)
            } else {
                samples.first().map(|s| s.1).unwrap_or([0.0, 0.0, 1.0])
            };
            let bbox_diag = len3(sub3(bmax, bmin));
            let (surface_kind, cylinder) = classify_face_surface(&samples, &face_verts, area_m2, normal_num_len, centroid_m, normal, bbox_diag);
            let adj_faces: Vec<u32> = adj_map.get(&fid).map(|s| s.iter().copied().collect()).unwrap_or_default();

            let topo = FaceTopologySi {
                face_id: fid,
                body: body.name.clone(),
                surface_kind,
                area_m2,
                centroid_m,
                normal,
                bbox_min_m: bmin,
                bbox_max_m: bmax,
                adj_faces,
            };
            face_summaries.push(topo.clone());
            analyzed_faces.push(AnalyzedFace { topo, cylinder, tris: tris_pts });
        }

        let mut edge_summaries = Vec::with_capacity(body.edges_m.len());
        for (eid, poly) in body.edges_m.iter().enumerate() {
            let start_m = poly.first().copied().unwrap_or([0.0; 3]);
            let end_m = poly.last().copied().unwrap_or(start_m);
            let mut length_m = 0.0;
            for pair in poly.windows(2) {
                length_m += len3(sub3(pair[1], pair[0]));
            }
            let midpoint_m = if length_m > 1.0e-15 && poly.len() >= 2 {
                let half = 0.5 * length_m;
                let mut acc = 0.0;
                let mut mid = scale3(add3(start_m, end_m), 0.5);
                for pair in poly.windows(2) {
                    let seg = sub3(pair[1], pair[0]);
                    let sl = len3(seg);
                    if acc + sl >= half && sl > 1.0e-18 {
                        let t = ((half - acc) / sl).clamp(0.0, 1.0);
                        mid = add3(pair[0], scale3(seg, t));
                        break;
                    }
                    acc += sl;
                }
                mid
            } else {
                scale3(add3(start_m, end_m), 0.5)
            };
            let (bbox_min_m, bbox_max_m) = bbox_of_verts(poly);
            edge_summaries.push(EdgeTopologySi {
                edge_id: eid as u32,
                body: body.name.clone(),
                length_m,
                start_m,
                end_m,
                midpoint_m,
                bbox_min_m,
                bbox_max_m,
            });
        }

        out.push(AnalyzedBody {
            summary: BodyTopologySi { body: body.name.clone(), faces: face_summaries, edges: edge_summaries },
            faces: analyzed_faces,
            edge_polylines: body.edges_m.clone(),
        });
    }

    out
}

fn parse_vec3_opt(val: Option<&Value>) -> Result<Option<[f64; 3]>, String> {
    let Some(v) = val else {
        return Ok(None);
    };
    if v.is_null() {
        return Ok(None);
    }
    let arr = v.as_array().filter(|a| a.len() == 3).ok_or_else(|| format!("expected 3-element numeric vector, got {v}"))?;
    let x = arr[0].as_f64().ok_or_else(|| format!("vector[0] is not a number: {}", arr[0]))?;
    let y = arr[1].as_f64().ok_or_else(|| format!("vector[1] is not a number: {}", arr[1]))?;
    let z = arr[2].as_f64().ok_or_else(|| format!("vector[2] is not a number: {}", arr[2]))?;
    Ok(Some([x, y, z]))
}

fn parse_axis_opt(val: Option<&Value>) -> Result<Option<[f64; 3]>, String> {
    let Some(v) = val else {
        return Ok(None);
    };
    if v.is_null() {
        return Ok(None);
    }
    if let Some(s) = v.as_str() {
        let ax = match s.trim().to_ascii_lowercase().as_str() {
            "x" | "+x" => [1.0, 0.0, 0.0],
            "-x" => [-1.0, 0.0, 0.0],
            "y" | "+y" => [0.0, 1.0, 0.0],
            "-y" => [0.0, -1.0, 0.0],
            "z" | "+z" => [0.0, 0.0, 1.0],
            "-z" => [0.0, 0.0, -1.0],
            other => return Err(format!("invalid axis '{other}'; expected x/y/z or [x,y,z]")),
        };
        return Ok(Some(ax));
    }
    let vec = parse_vec3_opt(Some(v))?.ok_or_else(|| format!("invalid axis: {v}"))?;
    if len3(vec) <= 1.0e-12 {
        return Err("axis vector must be non-zero".to_string());
    }
    Ok(Some(norm3(vec)))
}

fn face_match_json(kind: &str, f: &AnalyzedFace) -> Value {
    let mut obj = json!({
        "kind": kind,
        "match_type": "face",
        "face": f.topo,
        "face_id": f.topo.face_id,
        "body": f.topo.body,
        "surface_kind": f.topo.surface_kind,
        "area_m2": f.topo.area_m2,
        "centroid_m": f.topo.centroid_m,
        "centroid_mm": scale3(f.topo.centroid_m, M_TO_MM),
        "normal": f.topo.normal,
    });
    if let (Some(cyl), Some(map)) = (f.cylinder, obj.as_object_mut()) {
        map.insert("radius_m".to_string(), json!(cyl.radius_m));
        map.insert("axis".to_string(), json!(cyl.axis));
        map.insert("center_m".to_string(), json!(cyl.center_m));
    }
    obj
}

fn faces_list_json(kind: &str, matches: &[&AnalyzedFace]) -> Value {
    let faces_json: Vec<Value> = matches
        .iter()
        .map(|f| {
            let mut item = json!({
                "face_id": f.topo.face_id,
                "body": f.topo.body,
                "surface_kind": f.topo.surface_kind,
                "area_m2": f.topo.area_m2,
                "centroid_m": f.topo.centroid_m,
                "centroid_mm": scale3(f.topo.centroid_m, M_TO_MM),
                "normal": f.topo.normal,
                "bbox_min_m": f.topo.bbox_min_m,
                "bbox_max_m": f.topo.bbox_max_m,
                "adj_faces": f.topo.adj_faces,
            });
            if let (Some(cyl), Some(map)) = (f.cylinder, item.as_object_mut()) {
                map.insert("radius_m".to_string(), json!(cyl.radius_m));
                map.insert("axis".to_string(), json!(cyl.axis));
                map.insert("center_m".to_string(), json!(cyl.center_m));
            }
            item
        })
        .collect();
    let centroids_mm: Vec<[f64; 3]> = matches.iter().map(|f| scale3(f.topo.centroid_m, M_TO_MM)).collect();
    json!({
        "kind": kind,
        "match_type": "faces",
        "count": matches.len(),
        "faces": faces_json,
        "centroids_mm": centroids_mm,
    })
}

/// Exact Euclidean distance from point `p` to triangle `(a, b, c)` (Ericson Voronoi regions).
fn point_to_triangle_dist(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let ac = sub3(c, a);
    let ap = sub3(p, a);
    let d1 = dot3(ab, ap);
    let d2 = dot3(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return len3(ap);
    }

    let bp = sub3(p, b);
    let d3 = dot3(ab, bp);
    let d4 = dot3(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return len3(bp);
    }

    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        let q = add3(a, scale3(ab, v));
        return len3(sub3(p, q));
    }

    let cp = sub3(p, c);
    let d5 = dot3(ab, cp);
    let d6 = dot3(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return len3(cp);
    }

    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        let q = add3(a, scale3(ac, w));
        return len3(sub3(p, q));
    }

    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        let q = add3(b, scale3(sub3(c, b), w));
        return len3(sub3(p, q));
    }

    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let q = add3(add3(a, scale3(ab, v)), scale3(ac, w));
    len3(sub3(p, q))
}

fn point_to_segment_dist(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = sub3(b, a);
    let len2 = dot3(ab, ab);
    if len2 <= 1.0e-24 {
        return len3(sub3(p, a));
    }
    let t = (dot3(sub3(p, a), ab) / len2).clamp(0.0, 1.0);
    len3(sub3(p, add3(a, scale3(ab, t))))
}

fn point_to_polyline_dist(p: [f64; 3], poly: &[[f64; 3]]) -> f64 {
    match poly.len() {
        0 => f64::INFINITY,
        1 => len3(sub3(p, poly[0])),
        _ => poly.windows(2).map(|seg| point_to_segment_dist(p, seg[0], seg[1])).fold(f64::INFINITY, f64::min),
    }
}

fn number_to_json(v: f64) -> Result<Value, String> {
    if !v.is_finite() {
        return Err(format!("non-finite numeric expression result: {v}"));
    }
    let rounded = v.round();
    if (v - rounded).abs() <= 1.0e-12 && rounded.abs() < 9.0e15 { Ok(json!(rounded as i64)) } else { Ok(json!(v)) }
}

fn value_to_template_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                let r = f.round();
                if (f - r).abs() <= 1.0e-12 && r.abs() < 9.0e15 { (r as i64).to_string() } else { format!("{f}") }
            } else {
                n.to_string()
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn parse_select_shorthand(inner: &str) -> Result<Value, String> {
    let trimmed = inner.trim();
    if trimmed.starts_with('{') {
        return serde_json::from_str::<Value>(trimmed).map_err(|e| format!("invalid JSON inside $select(...): {e}"));
    }
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for ch in trimmed.chars() {
        match ch {
            '[' | '{' | '(' => {
                depth += 1;
                cur.push(ch);
            }
            ']' | '}' | ')' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => {
                if !cur.trim().is_empty() {
                    tokens.push(cur.trim().to_string());
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        tokens.push(cur.trim().to_string());
    }
    if tokens.is_empty() {
        return Err("empty $select(...) expression".to_string());
    }

    let mut obj = Map::new();
    for (idx, tok) in tokens.iter().enumerate() {
        if let Some((k, v)) = tok.split_once('=') {
            let key = k.trim().to_string();
            let v_str = v.trim();
            let parsed = serde_json::from_str::<Value>(v_str).unwrap_or_else(|_| Value::String(v_str.trim_matches('"').to_string()));
            obj.insert(key, parsed);
        } else if idx == 0 {
            if let Some((kind_part, field_part)) = tok.split_once('.') {
                obj.insert("kind".to_string(), Value::String(kind_part.trim().to_string()));
                obj.insert("field".to_string(), Value::String(field_part.trim().to_string()));
            } else {
                obj.insert("kind".to_string(), Value::String(tok.trim().to_string()));
            }
        } else {
            return Err(format!("invalid $select(...) token '{tok}'; expected key=value"));
        }
    }
    Ok(Value::Object(obj))
}

fn extract_select_field(res: &Value, field: Option<&str>) -> Result<Value, String> {
    if let Some(f) = field.map(str::trim).filter(|s| !s.is_empty()) {
        let mut cur = res;
        for part in f.split('.') {
            cur = cur.get(part).ok_or_else(|| format!("$select field '{f}' not found in query result"))?;
        }
        return Ok(cur.clone());
    }
    for key in ["centroid_mm", "midpoint_mm", "centroids_mm", "midpoints_mm"] {
        if let Some(v) = res.get(key) {
            return Ok(v.clone());
        }
    }
    Ok(res.clone())
}

fn eval_select_query(
    host: &mut SolidCraftHost,
    query_val: &Value,
    extra_field: Option<&str>,
    vars: &BTreeMap<String, Value>,
) -> Result<Value, String> {
    let resolved_q = resolve_batch_value(host, query_val, vars)?;
    let field = extra_field.or_else(|| resolved_q.get("field").or_else(|| resolved_q.get("extract")).and_then(Value::as_str));
    let res = host.query_topology_si(&resolved_q)?;
    extract_select_field(&res, field)
}

fn resolve_template_expr(expr: &str, vars: &BTreeMap<String, Value>) -> Result<Value, String> {
    let trimmed = expr.trim();
    if let Some(v) = vars.get(trimmed) {
        return Ok(v.clone());
    }
    // Check standalone `var[idx]` indexing into a JSON array variable (preserves non-numeric
    // array elements such as strings or nested arrays, while letting `arr[0] + arr[1]` fall
    // through to `eval_arith_expr`).
    if let Some(open) = trimmed.find('[')
        && trimmed.ends_with(']')
    {
        let var_name = trimmed[..open].trim();
        let idx_expr = trimmed[(open + 1)..(trimmed.len() - 1)].trim();
        let is_ident = !var_name.is_empty() && var_name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if is_ident
            && !idx_expr.contains(']')
            && let Some(Value::Array(arr)) = vars.get(var_name)
        {
            let idx_val = eval_arith_expr(idx_expr, vars)?;
            let idx = idx_val.round() as isize;
            if idx < 0 || (idx as usize) >= arr.len() {
                return Err(format!("array index {idx} out of bounds for '{var_name}' (len {})", arr.len()));
            }
            return Ok(arr[idx as usize].clone());
        }
    }
    let val = eval_arith_expr(trimmed, vars)?;
    number_to_json(val)
}

fn resolve_batch_string(host: &mut SolidCraftHost, s: &str, vars: &BTreeMap<String, Value>) -> Result<Value, String> {
    let trimmed = s.trim();
    // Standalone `$select(...)` expression.
    if let Some(rest) = trimmed.strip_prefix("$select(")
        && let Some(inner) = rest.strip_suffix(')')
    {
        let q = parse_select_shorthand(inner)?;
        return eval_select_query(host, &q, None, vars);
    }

    if !s.contains("{{") {
        return Ok(Value::String(s.to_string()));
    }

    // Standalone `{{ expr }}` preserves native JSON types (numbers, arrays, objects).
    if let Some(rest) = trimmed.strip_prefix("{{")
        && let Some(inner) = rest.strip_suffix("}}")
        && !inner.contains("{{")
        && !inner.contains("}}")
    {
        return resolve_template_expr(inner, vars);
    }

    // Interpolated string with one or more `{{ expr }}` spans.
    let mut out = String::with_capacity(s.len());
    let mut cursor = s;
    while let Some(start) = cursor.find("{{") {
        out.push_str(&cursor[..start]);
        let after = &cursor[(start + 2)..];
        let Some(end) = after.find("}}") else {
            return Err(format!("unclosed '{{{{' template in '{s}'"));
        };
        let expr = &after[..end];
        let resolved = resolve_template_expr(expr, vars)?;
        out.push_str(&value_to_template_string(&resolved));
        cursor = &after[(end + 2)..];
    }
    out.push_str(cursor);
    Ok(Value::String(out))
}

fn resolve_batch_value(host: &mut SolidCraftHost, val: &Value, vars: &BTreeMap<String, Value>) -> Result<Value, String> {
    match val {
        Value::String(s) => resolve_batch_string(host, s, vars),
        Value::Array(arr) => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                out.push(resolve_batch_value(host, item, vars)?);
            }
            Ok(Value::Array(out))
        }
        Value::Object(map) => {
            if let Some(sel) = map.get("$select") {
                let extra_field = map.get("field").or_else(|| map.get("extract")).and_then(Value::as_str);
                return eval_select_query(host, sel, extra_field, vars);
            }
            let mut out = Map::with_capacity(map.len());
            for (k, v) in map {
                out.insert(k.clone(), resolve_batch_value(host, v, vars)?);
            }
            Ok(Value::Object(out))
        }
        other => Ok(other.clone()),
    }
}

fn execute_batch_steps(
    host: &mut SolidCraftHost,
    steps: &[Value],
    vars: &mut BTreeMap<String, Value>,
    results: &mut Vec<Value>,
    steps_executed: &mut usize,
) -> Result<(), String> {
    for (step_idx, step) in steps.iter().enumerate() {
        let Some(obj) = step.as_object() else {
            return Err(format!("batch step #{step_idx} must be a JSON object"));
        };

        if let Some(repeat_spec) = obj.get("repeat") {
            let sub_steps =
                obj.get("steps").and_then(Value::as_array).ok_or_else(|| format!("batch repeat step #{step_idx} missing 'steps' array"))?;
            let resolved_repeat = resolve_batch_value(host, repeat_spec, vars)?;
            let rep_obj = resolved_repeat.as_object().ok_or_else(|| format!("batch repeat step #{step_idx}: 'repeat' must be an object"))?;
            let var_name = rep_obj.get("var").and_then(Value::as_str).unwrap_or("i").to_string();

            let iter_values: Vec<Value> = if let Some(vals) = rep_obj.get("values") {
                vals.as_array().ok_or_else(|| format!("batch repeat step #{step_idx}: 'values' must be an array"))?.clone()
            } else {
                let start = rep_obj.get("start").and_then(Value::as_f64).unwrap_or(0.0);
                let end =
                    rep_obj.get("end").and_then(Value::as_f64).ok_or_else(|| format!("batch repeat step #{step_idx}: requires 'values' or 'end'"))?;
                let step_inc = rep_obj.get("step").and_then(Value::as_f64).unwrap_or(1.0);
                let inclusive = rep_obj.get("inclusive").and_then(Value::as_bool).unwrap_or(false);
                if step_inc.abs() <= 1.0e-15 {
                    return Err(format!("batch repeat step #{step_idx}: 'step' must be non-zero"));
                }
                let mut vs = Vec::new();
                const MAX_REPEAT_ITERS: usize = 10_000;
                for k in 0..MAX_REPEAT_ITERS {
                    let cur = start + (k as f64) * step_inc;
                    let keep = if step_inc > 0.0 {
                        if inclusive { cur <= end + 1.0e-12 } else { cur < end - 1.0e-12 }
                    } else if inclusive {
                        cur >= end - 1.0e-12
                    } else {
                        cur > end + 1.0e-12
                    };
                    if !keep {
                        break;
                    }
                    vs.push(number_to_json(cur)?);
                }
                vs
            };

            let prev = vars.get(&var_name).cloned();
            for val in iter_values {
                vars.insert(var_name.clone(), val);
                execute_batch_steps(host, sub_steps, vars, results, steps_executed)?;
            }
            if let Some(old) = prev {
                vars.insert(var_name, old);
            } else {
                vars.remove(&var_name);
            }
            continue;
        }

        let cmd_val =
            obj.get("cmd").or_else(|| obj.get("command")).or_else(|| obj.get("id")).ok_or_else(|| format!("batch step #{step_idx} missing 'cmd'"))?;
        let resolved_cmd = resolve_batch_value(host, cmd_val, vars)?;
        let cmd_str = resolved_cmd.as_str().ok_or_else(|| format!("batch step #{step_idx}: 'cmd' must be a string"))?.to_string();
        let raw_params = obj.get("params").cloned().unwrap_or_else(|| json!({}));
        let resolved_params = resolve_batch_value(host, &raw_params, vars)?;
        let reply = host.execute(&cmd_str, resolved_params).map_err(|e| format!("batch step #{step_idx} ({cmd_str}): {e}"))?;
        results.push(reply);
        *steps_executed += 1;
    }
    Ok(())
}

fn check_batch_assertion(idx: usize, a: &Value, measure: &MeasureSummarySi) -> Result<(), String> {
    let kind = a.get("kind").and_then(Value::as_str).ok_or_else(|| format!("assertion #{idx} missing 'kind'"))?;
    let body_name = a.get("body").and_then(Value::as_str);
    let abs_tol = a.get("abs_tol").and_then(Value::as_f64);
    let rel_tol = a.get("rel_tol").and_then(Value::as_f64);

    let find_body = |name: &str| -> Result<&BodyMeasureSi, String> {
        measure
            .bodies
            .iter()
            .find(|b| b.name == name || b.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("assertion #{idx} ({kind}): body '{name}' not found"))
    };

    let scalar_tol = |expected: f64, default_rel: f64, default_abs: f64| -> f64 {
        if abs_tol.is_none() && rel_tol.is_none() {
            default_abs.max(default_rel * expected.abs())
        } else {
            abs_tol.unwrap_or(0.0).max(rel_tol.unwrap_or(0.0) * expected.abs())
        }
    };

    match kind {
        "volume_m3" => {
            let expected =
                a.get("expected").and_then(Value::as_f64).ok_or_else(|| format!("assertion #{idx} (volume_m3) missing numeric 'expected'"))?;
            let actual = match body_name {
                Some(bn) => find_body(bn)?.volume_m3,
                None => measure.total_volume_m3,
            };
            let tol = scalar_tol(expected, 1.0e-2, 1.0e-9);
            if (actual - expected).abs() > tol {
                return Err(format!("assertion #{idx} (volume_m3) failed: expected {expected:.6e}, got {actual:.6e} (tol {tol:.6e})"));
            }
            Ok(())
        }
        "area_m2" => {
            let expected =
                a.get("expected").and_then(Value::as_f64).ok_or_else(|| format!("assertion #{idx} (area_m2) missing numeric 'expected'"))?;
            let actual = match body_name {
                Some(bn) => find_body(bn)?.area_m2,
                None => measure.total_area_m2,
            };
            let tol = scalar_tol(expected, 1.0e-2, 1.0e-9);
            if (actual - expected).abs() > tol {
                return Err(format!("assertion #{idx} (area_m2) failed: expected {expected:.6e}, got {actual:.6e} (tol {tol:.6e})"));
            }
            Ok(())
        }
        "body_count" => {
            let expected =
                a.get("expected").and_then(Value::as_f64).ok_or_else(|| format!("assertion #{idx} (body_count) missing numeric 'expected'"))?;
            let actual = measure.body_count as f64;
            let tol = scalar_tol(expected, 0.0, 0.0);
            if (actual - expected).abs() > tol {
                return Err(format!("assertion #{idx} (body_count) failed: expected {expected}, got {actual} (tol {tol})"));
            }
            Ok(())
        }
        "bbox_size_m" => {
            let exp_vec = parse_vec3_opt(a.get("expected"))?
                .ok_or_else(|| format!("assertion #{idx} (bbox_size_m) requires 3-element 'expected' [dx,dy,dz]"))?;
            let (bmin, bmax) = match body_name {
                Some(bn) => {
                    let b = find_body(bn)?;
                    (b.bbox_min_m, b.bbox_max_m)
                }
                None => (measure.bbox_min_m, measure.bbox_max_m),
            };
            let actual = sub3(bmax, bmin);
            for k in 0..3 {
                let tol = scalar_tol(exp_vec[k], 1.0e-2, 1.0e-6);
                if (actual[k] - exp_vec[k]).abs() > tol {
                    return Err(format!(
                        "assertion #{idx} (bbox_size_m[{k}]) failed: expected {:.6}, got {:.6} (tol {:.6})",
                        exp_vec[k], actual[k], tol
                    ));
                }
            }
            Ok(())
        }
        other => Err(format!("assertion #{idx}: unknown kind '{other}'; valid: volume_m3, area_m2, body_count, bbox_size_m")),
    }
}

/// Recursive-descent arithmetic expression evaluator for `{{expr}}` batch templates.
/// Supports `+`, `-`, `*`, `/`, `%`, unary `+/-`, parentheses, array indexing `arr[i]`,
/// numeric variables from `vars`, constants (`pi`, `tau`, `e`), and standard math functions.
fn eval_arith_expr(input: &str, vars: &BTreeMap<String, Value>) -> Result<f64, String> {
    struct Parser<'a> {
        src: &'a [u8],
        pos: usize,
        vars: &'a BTreeMap<String, Value>,
    }

    impl<'a> Parser<'a> {
        fn skip_ws(&mut self) {
            while self.pos < self.src.len() && self.src[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }

        fn peek(&mut self) -> Option<u8> {
            self.skip_ws();
            self.src.get(self.pos).copied()
        }

        fn parse_expr(&mut self) -> Result<f64, String> {
            self.parse_add()
        }

        fn parse_add(&mut self) -> Result<f64, String> {
            let mut lhs = self.parse_mul()?;
            loop {
                match self.peek() {
                    Some(b'+') => {
                        self.pos += 1;
                        lhs += self.parse_mul()?;
                    }
                    Some(b'-') => {
                        self.pos += 1;
                        lhs -= self.parse_mul()?;
                    }
                    _ => break,
                }
            }
            Ok(lhs)
        }

        fn parse_mul(&mut self) -> Result<f64, String> {
            let mut lhs = self.parse_unary()?;
            loop {
                match self.peek() {
                    Some(b'*') => {
                        self.pos += 1;
                        lhs *= self.parse_unary()?;
                    }
                    Some(b'/') => {
                        self.pos += 1;
                        let rhs = self.parse_unary()?;
                        if rhs.abs() <= 1.0e-30 {
                            return Err("division by zero in template expression".to_string());
                        }
                        lhs /= rhs;
                    }
                    Some(b'%') => {
                        self.pos += 1;
                        let rhs = self.parse_unary()?;
                        if rhs.abs() <= 1.0e-30 {
                            return Err("modulo by zero in template expression".to_string());
                        }
                        lhs %= rhs;
                    }
                    _ => break,
                }
            }
            Ok(lhs)
        }

        fn parse_unary(&mut self) -> Result<f64, String> {
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    self.parse_unary()
                }
                Some(b'-') => {
                    self.pos += 1;
                    Ok(-self.parse_unary()?)
                }
                _ => self.parse_primary(),
            }
        }

        fn parse_primary(&mut self) -> Result<f64, String> {
            let Some(ch) = self.peek() else {
                return Err("unexpected end of template expression".to_string());
            };
            if ch == b'(' {
                self.pos += 1;
                let v = self.parse_expr()?;
                if self.peek() != Some(b')') {
                    return Err("expected ')' in template expression".to_string());
                }
                self.pos += 1;
                return Ok(v);
            }
            if ch.is_ascii_digit() || ch == b'.' {
                let start = self.pos;
                while self.pos < self.src.len() && (self.src[self.pos].is_ascii_digit() || self.src[self.pos] == b'.') {
                    self.pos += 1;
                }
                if self.pos < self.src.len() && (self.src[self.pos] == b'e' || self.src[self.pos] == b'E') {
                    self.pos += 1;
                    if self.pos < self.src.len() && (self.src[self.pos] == b'+' || self.src[self.pos] == b'-') {
                        self.pos += 1;
                    }
                    while self.pos < self.src.len() && self.src[self.pos].is_ascii_digit() {
                        self.pos += 1;
                    }
                }
                let s = std::str::from_utf8(&self.src[start..self.pos]).map_err(|_| "invalid utf-8 in number".to_string())?;
                return s.parse::<f64>().map_err(|_| format!("invalid number '{s}' in template expression"));
            }
            if ch.is_ascii_alphabetic() || ch == b'_' {
                let start = self.pos;
                while self.pos < self.src.len() && (self.src[self.pos].is_ascii_alphanumeric() || self.src[self.pos] == b'_') {
                    self.pos += 1;
                }
                let ident = std::str::from_utf8(&self.src[start..self.pos]).map_err(|_| "invalid utf-8 in identifier".to_string())?;

                // Function call: ident(arg0, ...)
                if self.peek() == Some(b'(') {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if self.peek() != Some(b')') {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek() == Some(b',') {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if self.peek() != Some(b')') {
                        return Err(format!("expected ')' after arguments to '{ident}'"));
                    }
                    self.pos += 1;
                    return eval_math_fn(ident, &args);
                }

                // Array indexing: ident[expr]
                if self.peek() == Some(b'[') {
                    self.pos += 1;
                    let idx_f = self.parse_expr()?;
                    if self.peek() != Some(b']') {
                        return Err(format!("expected ']' after index on '{ident}'"));
                    }
                    self.pos += 1;
                    let arr = self.vars.get(ident).and_then(Value::as_array).ok_or_else(|| format!("variable '{ident}' is not an array"))?;
                    let idx = idx_f.round() as isize;
                    if idx < 0 || (idx as usize) >= arr.len() {
                        return Err(format!("index {idx} out of bounds for '{ident}'"));
                    }
                    return json_to_f64(&arr[idx as usize]).ok_or_else(|| format!("element {ident}[{idx}] is not numeric"));
                }

                // Variable lookup first, then built-in math constants.
                if let Some(v) = self.vars.get(ident) {
                    return json_to_f64(v).ok_or_else(|| format!("variable '{ident}' is not numeric: {v}"));
                }
                return match ident {
                    "pi" | "PI" => Ok(std::f64::consts::PI),
                    "tau" | "TAU" => Ok(std::f64::consts::TAU),
                    "e" | "E" => Ok(std::f64::consts::E),
                    _ => Err(format!("unknown variable '{ident}' in template expression")),
                };
            }
            Err(format!("unexpected character '{}' in template expression", ch as char))
        }
    }

    let mut parser = Parser { src: input.as_bytes(), pos: 0, vars };
    let val = parser.parse_expr()?;
    if parser.peek().is_some() {
        return Err(format!("unexpected trailing tokens '{}' in template expression '{input}'", &input[parser.pos..]));
    }
    Ok(val)
}

fn json_to_f64(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
}

fn eval_math_fn(name: &str, args: &[f64]) -> Result<f64, String> {
    let check_n = |want: usize| -> Result<(), String> {
        if args.len() != want { Err(format!("function '{name}' expects {want} argument(s), got {}", args.len())) } else { Ok(()) }
    };
    match name {
        "sin" => {
            check_n(1)?;
            Ok(args[0].sin())
        }
        "cos" => {
            check_n(1)?;
            Ok(args[0].cos())
        }
        "tan" => {
            check_n(1)?;
            Ok(args[0].tan())
        }
        "asin" => {
            check_n(1)?;
            Ok(args[0].asin())
        }
        "acos" => {
            check_n(1)?;
            Ok(args[0].acos())
        }
        "atan" => {
            check_n(1)?;
            Ok(args[0].atan())
        }
        "atan2" => {
            check_n(2)?;
            Ok(args[0].atan2(args[1]))
        }
        "sqrt" => {
            check_n(1)?;
            if args[0] < 0.0 {
                return Err("sqrt of negative number in template expression".to_string());
            }
            Ok(args[0].sqrt())
        }
        "abs" => {
            check_n(1)?;
            Ok(args[0].abs())
        }
        "floor" => {
            check_n(1)?;
            Ok(args[0].floor())
        }
        "ceil" => {
            check_n(1)?;
            Ok(args[0].ceil())
        }
        "round" => {
            check_n(1)?;
            Ok(args[0].round())
        }
        "min" => {
            check_n(2)?;
            Ok(args[0].min(args[1]))
        }
        "max" => {
            check_n(2)?;
            Ok(args[0].max(args[1]))
        }
        "pow" => {
            check_n(2)?;
            Ok(args[0].powf(args[1]))
        }
        "deg2rad" => {
            check_n(1)?;
            Ok(args[0].to_radians())
        }
        "rad2deg" => {
            check_n(1)?;
            Ok(args[0].to_degrees())
        }
        _ => Err(format!("unknown math function '{name}' in template expression")),
    }
}

pub fn parameters_from_session(session: &Session) -> Vec<ParamSummary> {
    let defs: Vec<solidcraft_doc::expr::ParamDef> = session
        .doc
        .params
        .iter()
        .map(|p| solidcraft_doc::expr::ParamDef { name: p.name.clone(), expr: p.expr.clone(), unit: p.unit.clone() })
        .collect();
    let (env, _) = solidcraft_doc::expr::eval_params(&defs, 1.0);
    let mut out = Vec::with_capacity(session.doc.params.len());
    for p in &session.doc.params {
        let val_mm =
            env.get(&p.name).map(|&v| solidcraft_doc::expr::reported_value(v)).unwrap_or_else(|| p.expr.trim().parse::<f64>().unwrap_or(0.0));
        let unit = p.unit.clone();
        let val_si = match unit.as_str() {
            "mm" => val_mm * MM_TO_M,
            "cm" => val_mm * 1e-2,
            "m" => val_mm,
            "in" => val_mm * 0.0254,
            "deg" => val_mm.to_radians(),
            _ => val_mm,
        };
        out.push(ParamSummary {
            name: p.name.clone(),
            expression: p.expr.clone(),
            unit,
            value_mm: val_mm,
            value_si: val_si,
            comment: p.comment.clone(),
            model: p.model,
        });
    }
    out
}

pub fn features_from_session(session: &Session) -> Vec<FeatureSummary> {
    let marker = session.doc.marker;
    let results = &session.model.results;
    session
        .doc
        .features
        .iter()
        .enumerate()
        .map(|(idx, f)| {
            let rolled_back = marker.is_some_and(|m| idx >= m);
            let error = results.get(idx).and_then(|r| r.error.as_ref()).map(ToString::to_string);
            let warning = results.get(idx).and_then(|r| r.warning.as_ref()).map(ToString::to_string);
            FeatureSummary {
                index: idx,
                id: f.id,
                name: f.name.clone(),
                kind: variant_name(&f.kind),
                suppressed: f.suppressed,
                rolled_back,
                has_error: error.is_some(),
                error,
                warning,
            }
        })
        .collect()
}

pub fn components_from_session(session: &Session) -> Vec<ComponentSummary> {
    session.doc.components.iter().map(|c| ComponentSummary { id: c.id, name: c.name.clone(), parent: c.parent }).collect()
}

/// The material areas of all sketches that close at least one region.
pub fn sketch_areas_si_from_session(session: &mut Session) -> Vec<SketchAreaSi> {
    session.model.evaluate(&session.doc);
    let base_state = session.model.state();
    let state = session.world_state().unwrap_or(base_state);
    let mut out = Vec::new();
    for ss in &state.sketches {
        let mut regions = Vec::new();
        let mut inside_mm = Vec::new();
        for (i, profile) in ss.profiles.iter().enumerate() {
            let Some(p) = point_inside(profile) else { continue };
            // a region that lies in an odd number of holes is itself a hole
            let depth = ss
                .profiles
                .iter()
                .enumerate()
                .filter(|(k, other)| {
                    *k != i && other.region.holes.iter().any(|h| loop_contains(h, p))
                })
                .count();
            if depth % 2 == 1 {
                continue;
            }
            let Some(outer) = outline_si(&profile.region.outer) else { continue };
            let holes = profile.region.holes.iter().filter_map(outline_si).collect();
            regions.push((outer, holes));
            inside_mm.push([p.x, p.y]);
        }
        if regions.is_empty() {
            continue;
        }
        let (o, x, y) = (ss.plane.origin, ss.plane.x, ss.plane.y);
        out.push(SketchAreaSi {
            feature_id: ss.feature,
            name: ss.name.clone(),
            origin_m: [o.x * MM_TO_M, o.y * MM_TO_M, o.z * MM_TO_M],
            x_dir: [x.x, x.y, x.z],
            y_dir: [y.x, y.y, y.z],
            regions,
            inside_mm,
        });
    }
    out
}

/// Points along a loop, close enough together for an inside test.
fn loop_points(l: &cad_values::Loop2) -> Vec<cad_values::Vec2> {
    l.segs
        .iter()
        .flat_map(|s| {
            let n = if matches!(s, cad_values::Seg2::Line { .. }) { 1 } else { 24 };
            (0..n).map(move |k| seg_at(s, k as f64 / n as f64))
        })
        .collect()
}

fn loop_contains(l: &cad_values::Loop2, p: cad_values::Vec2) -> bool {
    let pts = loop_points(l);
    let mut inside = false;
    let mut j = pts.len().wrapping_sub(1);
    for (i, a) in pts.iter().enumerate() {
        if let Some(b) = pts.get(j)
            && (a.y > p.y) != (b.y > p.y)
            && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// A point well inside the region: the middle of the widest span of a scan line across it.
fn point_inside(profile: &solidcraft_doc::sketch::Profile) -> Option<cad_values::Vec2> {
    let loops: Vec<Vec<cad_values::Vec2>> = profile.region.loops().map(loop_points).collect();
    let outer = loops.first()?;
    let (lo, hi) = outer.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), q| (l.min(q.y), h.max(q.y)));
    if !(hi > lo) {
        return None;
    }
    let mut best: Option<(f64, cad_values::Vec2)> = None;
    for k in 1..16 {
        // off the simple fractions, where the corners of drawn shapes lie
        let y = lo + (hi - lo) * (k as f64 + 0.137) / 16.5;
        let mut xs: Vec<f64> = Vec::new();
        for pts in &loops {
            for (i, a) in pts.iter().enumerate() {
                let Some(b) = pts.get((i + 1) % pts.len()) else { continue };
                if (a.y > y) != (b.y > y) {
                    xs.push(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y));
                }
            }
        }
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks_exact(2) {
            if let [a, b] = *pair
                && best.is_none_or(|(w, _)| b - a > w)
            {
                best = Some((b - a, cad_values::Vec2::new(0.5 * (a + b), y)));
            }
        }
    }
    best.map(|(_, p)| p)
}

/// The point of a segment at `t` in `[0, 1]`.
fn seg_at(s: &cad_values::Seg2, t: f64) -> cad_values::Vec2 {
    use cad_values::{Seg2, Vec2};
    let bezier = |p: &[Vec2]| {
        let mut q = p.to_vec();
        while q.len() > 1 {
            q = q.windows(2).map(|w| Vec2::new(w[0].x + t * (w[1].x - w[0].x), w[0].y + t * (w[1].y - w[0].y))).collect();
        }
        q.first().copied().unwrap_or(Vec2::new(0.0, 0.0))
    };
    match *s {
        Seg2::Line { a, b } => bezier(&[a, b]),
        Seg2::Arc { center, radius, start, sweep } => {
            let (sn, cs) = (start + t * sweep).sin_cos();
            Vec2::new(center.x + radius * cs, center.y + radius * sn)
        }
        Seg2::Cubic { p0, p1, p2, p3 } => bezier(&[p0, p1, p2, p3]),
        Seg2::Conic { a, apex, b, w } => {
            let (u0, u1, u2) = ((1.0 - t) * (1.0 - t), 2.0 * w * t * (1.0 - t), t * t);
            let d = u0 + u1 + u2;
            Vec2::new((u0 * a.x + u1 * apex.x + u2 * b.x) / d, (u0 * a.y + u1 * apex.y + u2 * b.y) / d)
        }
        Seg2::Bezier { n, p } => bezier(p.get(..=usize::from(n)).unwrap_or(&p)),
    }
}

/// A loop in metres. Conics and Béziers of higher degree become cubic pieces that match their position and slope.
fn outline_si(l: &cad_values::Loop2) -> Option<OutlineSi> {
    use cad_values::{Seg2, Vec2};
    let m = |p: Vec2| [p.x * MM_TO_M, p.y * MM_TO_M];
    let start = m(seg_at(l.segs.first()?, 0.0));
    let mut segs = Vec::new();
    for s in &l.segs {
        match *s {
            Seg2::Line { b, .. } => segs.push(OutlineSegSi::Line { to: m(b) }),
            Seg2::Arc { sweep, .. } => {
                // a three-point arc needs distinct ends, so a full circle is two halves
                let n = if sweep.abs() > std::f64::consts::PI * 1.5 { 2 } else { 1 };
                for k in 0..n {
                    let (t0, t1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                    segs.push(OutlineSegSi::Arc { mid: m(seg_at(s, 0.5 * (t0 + t1))), to: m(seg_at(s, t1)) });
                }
            }
            Seg2::Cubic { p1, p2, p3, .. } => segs.push(OutlineSegSi::Cubic { c1: m(p1), c2: m(p2), to: m(p3) }),
            Seg2::Conic { .. } | Seg2::Bezier { .. } => {
                let n = 8;
                let h = 1.0 / n as f64;
                let slope = |t: f64| {
                    let (t0, t1) = ((t - 1e-5).max(0.0), (t + 1e-5).min(1.0));
                    let (a, b) = (seg_at(s, t0), seg_at(s, t1));
                    Vec2::new((b.x - a.x) / (t1 - t0), (b.y - a.y) / (t1 - t0))
                };
                for k in 0..n {
                    let (t0, t1) = (k as f64 * h, (k + 1) as f64 * h);
                    let (a, b, da, db) = (seg_at(s, t0), seg_at(s, t1), slope(t0), slope(t1));
                    segs.push(OutlineSegSi::Cubic {
                        c1: m(Vec2::new(a.x + da.x * h / 3.0, a.y + da.y * h / 3.0)),
                        c2: m(Vec2::new(b.x - db.x * h / 3.0, b.y - db.y * h / 3.0)),
                        to: m(b),
                    });
                }
            }
        }
    }
    Some(OutlineSi { start, segs })
}

pub fn bodies_si_from_session(session: &mut Session) -> Vec<BodyTessSi> {
    session.model.evaluate(&session.doc);
    let base_state = session.model.state();
    let state = session.world_state().unwrap_or_else(|_| base_state.clone());

    let mut world_name_to_occ: std::collections::HashMap<String, (u64, Vec<u64>)> = std::collections::HashMap::new();
    if !session.doc.occurrences.is_empty() {
        let placements = session.doc.placements();
        let owners = session.doc.model_body_components(&base_state);
        let names = solidcraft_doc::WorldNames::new(&session.doc, &base_state);
        let mut by_comp: std::collections::HashMap<u64, Vec<&str>> = std::collections::HashMap::new();
        for (b, owner) in base_state.bodies.iter().zip(&owners) {
            by_comp.entry(*owner).or_default().push(b.name.as_str());
        }
        for (comp, path, _) in &placements {
            if let Some(body_names) = by_comp.get(comp) {
                for bname in body_names {
                    let wname = names.name(bname, *comp, path);
                    world_name_to_occ.insert(wname, (*comp, path.clone()));
                }
            }
        }
    }

    let mut out = Vec::with_capacity(state.bodies.len());
    for body in &state.bodies {
        let mesh = body.mesh();
        let verts_m: Vec<[f64; 3]> = mesh.positions.iter().map(|v| [v.x * MM_TO_M, v.y * MM_TO_M, v.z * MM_TO_M]).collect();
        let normals: Vec<[f64; 3]> = mesh.normals.iter().map(|n| [n.x, n.y, n.z]).collect();
        let edges_m: Vec<Vec<[f64; 3]>> =
            mesh.edges.iter().map(|poly| poly.iter().map(|v| [v.x * MM_TO_M, v.y * MM_TO_M, v.z * MM_TO_M]).collect()).collect();

        let (mut volume_m3, mut area_m2, mut centroid_m, mut bbox_min_m, mut bbox_max_m, faces_count, edges_count, vertices_count) =
            if let Ok(m) = body.measure() {
                (
                    m.volume * 1.0e-9,
                    m.area * 1.0e-6,
                    [m.centroid.x * MM_TO_M, m.centroid.y * MM_TO_M, m.centroid.z * MM_TO_M],
                    [m.bbox.min.x * MM_TO_M, m.bbox.min.y * MM_TO_M, m.bbox.min.z * MM_TO_M],
                    [m.bbox.max.x * MM_TO_M, m.bbox.max.y * MM_TO_M, m.bbox.max.z * MM_TO_M],
                    m.faces,
                    m.edges,
                    m.vertices,
                )
            } else {
                let (bmin, bmax) = bbox_of_verts(&verts_m);
                let c = [0.5 * (bmin[0] + bmax[0]), 0.5 * (bmin[1] + bmax[1]), 0.5 * (bmin[2] + bmax[2])];
                (0.0, 0.0, c, bmin, bmax, 0, edges_m.len(), verts_m.len())
            };

        let (tri_vol, tri_area, tri_com, inertia_unit_m5) = triangle_mass_properties_unit_density(&verts_m, &mesh.triangles, centroid_m);
        if volume_m3 <= 0.0 && tri_vol > 0.0 {
            volume_m3 = tri_vol;
            centroid_m = tri_com;
        }
        if area_m2 <= 0.0 && tri_area > 0.0 {
            area_m2 = tri_area;
        }
        if bbox_min_m == [0.0; 3] && bbox_max_m == [0.0; 3] && !verts_m.is_empty() {
            let (bmin, bmax) = bbox_of_verts(&verts_m);
            bbox_min_m = bmin;
            bbox_max_m = bmax;
        }

        let (component_id, path) = world_name_to_occ.get(&body.name).cloned().unwrap_or_else(|| {
            let occ = session.doc.occurrence_of(body.component).map(|o| o.id);
            (body.component, occ.into_iter().collect())
        });
        let occurrence_id = path.last().copied().unwrap_or(0);

        let face_names = solidcraft_doc::naming::face_names(body).as_ref().clone();

        out.push(BodyTessSi {
            name: body.name.clone(),
            feature_id: body.feature,
            component_id,
            occurrence_id,
            source_name: body.source_name.clone(),
            is_closed: body.is_closed(),
            is_surface: body.is_surface(),
            verts_m,
            normals,
            tris: mesh.triangles.clone(),
            tri_face: mesh.tri_face.clone(),
            edges_m,
            volume_m3,
            area_m2,
            centroid_m,
            bbox_min_m,
            bbox_max_m,
            faces_count,
            edges_count,
            vertices_count,
            inertia_unit_m5,
            face_names,
            path,
            grounded: false,
        });
    }
    let grounded = crate::assembly::assembly_si(session, &out).grounded;
    for (body, still) in out.iter_mut().zip(grounded) {
        body.grounded = still;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A host holding `n` independent boxes side by side, one timeline step each.
    fn host_with_boxes(n: usize) -> SolidCraftHost {
        let mut h = SolidCraftHost::new("Test");
        for k in 0..n {
            h.add_box_si(0.01, 0.01, 0.01, [0.03 * k as f64, 0.0, 0.0], "new").unwrap_or_else(|e| panic!("box {k}: {e}"));
        }
        h
    }

    fn ids(h: &SolidCraftHost) -> Vec<u64> {
        h.features().iter().map(|f| f.id).collect()
    }

    /// `timeline.rollback` reads `position` (the number of features kept active). A call that
    /// still sent `index` would be read as "no position" and roll to the end, so rolling back to
    /// 1 must leave the later features rolled back.
    #[test]
    fn rollback_to_moves_the_marker_by_position() {
        let mut h = host_with_boxes(3);
        let n = h.features().len();
        assert!(n >= 3, "three boxes make at least three steps, got {n}");
        h.rollback_to(Some(1)).expect("rollback to 1");
        assert_eq!(h.session.doc.marker, Some(1));
        let flags: Vec<bool> = h.features().iter().map(|f| f.rolled_back).collect();
        let want: Vec<bool> = (0..n).map(|i| i >= 1).collect();
        assert_eq!(flags, want, "features from position 1 on are rolled back");

        h.rollback_to(Some(0)).expect("rollback to 0");
        assert!(h.features().iter().all(|f| f.rolled_back), "position 0 rolls every feature back");

        h.rollback_to(None).expect("roll to end");
        assert_eq!(h.session.doc.marker, None);
        assert!(h.features().iter().all(|f| !f.rolled_back), "rolling to the end rebuilds every feature");
    }

    /// `timeline.delete` takes one feature as `feature` (an id), as the timeline's context menu
    /// and the Delete key send it.
    #[test]
    fn delete_takes_the_feature_key() {
        let mut h = host_with_boxes(3);
        let before = ids(&h);
        assert!(before.len() >= 3);
        let gone = before[1];
        h.execute("timeline.delete", json!({ "feature": gone })).expect("delete by feature id");
        let after = ids(&h);
        let want: Vec<u64> = before.iter().copied().filter(|id| *id != gone).collect();
        assert_eq!(after, want, "only the named feature is removed, the order of the rest is kept");
    }

    /// Where a timeline step ends up when it is dropped on the gap before step `slot` (`slot` =
    /// the number of steps for the gap after the last one): the order without the moved step
    /// with it inserted right before the step that was at `slot`. Derived from the meaning of
    /// the drop, not from the engine's index arithmetic.
    fn order_after_drop(ids: &[u64], from: usize, slot: usize) -> Vec<u64> {
        let moved = ids[from];
        let mut rest: Vec<u64> = ids.iter().copied().filter(|id| *id != moved).collect();
        let at = if slot >= ids.len() {
            rest.len()
        } else if ids[slot] == moved {
            from
        } else {
            rest.iter().position(|id| *id == ids[slot]).unwrap_or(rest.len())
        };
        rest.insert(at, moved);
        rest
    }

    /// Every drop slot of every step: reordering by `feature` id and `position` yields the
    /// order the drop describes (a drop on the gap right before or after the step moves nothing).
    #[test]
    fn timeline_drop_slot_maps_to_the_reorder_position() {
        let n = host_with_boxes(3).features().len();
        for from in 0..n {
            for slot in 0..=n {
                let mut h = host_with_boxes(3);
                let before = ids(&h);
                assert_eq!(before.len(), n);
                let pos = reorder_position(from, slot, n);
                if pos != from {
                    h.execute("timeline.reorder", json!({ "feature": before[from], "position": pos }))
                        .unwrap_or_else(|e| panic!("from {from} slot {slot} position {pos}: {e}"));
                }
                assert_eq!(ids(&h), order_after_drop(&before, from, slot), "dropping step {from} on slot {slot} (position {pos})");
            }
        }
    }

    /// A position past the end means the last slot, so a drop after the last step cannot fail.
    #[test]
    fn reorder_past_the_end_uses_the_last_slot() {
        let mut h = host_with_boxes(3);
        let before = ids(&h);
        h.execute("timeline.reorder", json!({ "feature": before[0], "position": before.len() + 5 })).expect("reorder past the end");
        let mut want = before.clone();
        let first = want.remove(0);
        want.push(first);
        assert_eq!(ids(&h), want);
    }

    #[test]
    fn command_input_schema_describes_typed_commands() {
        let h = SolidCraftHost::default();
        let reorder = h.command_input_schema("timeline.reorder").expect("timeline.reorder has a typed contract");
        for key in ["feature", "position"] {
            assert!(reorder.pointer(&format!("/properties/{key}")).is_some(), "timeline.reorder schema names `{key}`: {reorder}");
        }
        let rollback = h.command_input_schema("timeline.rollback").expect("timeline.rollback has a typed contract");
        assert!(rollback.pointer("/properties/position").is_some(), "timeline.rollback schema names `position`: {rollback}");
        assert!(h.command_input_schema("no.such.command").is_none());
    }

    #[test]
    fn command_selection_params_need_a_command_that_takes_a_selection() {
        let h = host_with_boxes(1);
        assert!(h.command_selection_params("no.such.command").is_none());
        // reordering is not started from a selection of geometry
        assert!(h.command_selection_params("timeline.reorder").is_none());
    }

    #[test]
    fn command_summaries_carry_the_parameter_text() {
        let h = SolidCraftHost::default();
        let cmds = h.commands();
        let reorder = cmds.iter().find(|c| c.id == "timeline.reorder").expect("timeline.reorder is listed");
        assert!(reorder.params.contains("position"), "params text: {}", reorder.params);
        let rollback = cmds.iter().find(|c| c.id == "timeline.rollback").expect("timeline.rollback is listed");
        assert!(rollback.params.contains("position"), "params text: {}", rollback.params);
    }

    #[test]
    fn reorder_position_maps_drop_gaps_to_indices() {
        // moving forward: the gap after the target feature is one index later than the feature
        assert_eq!(reorder_position(0, 3, 4), 2);
        assert_eq!(reorder_position(1, 2, 4), 1);
        // moving back: the gap index is the new index
        assert_eq!(reorder_position(3, 1, 4), 1);
        assert_eq!(reorder_position(2, 0, 4), 0);
        // past the end means the last slot; an empty history stays at 0
        assert_eq!(reorder_position(0, 10, 4), 3);
        assert_eq!(reorder_position(0, 0, 0), 0);
    }

    #[test]
    fn variant_name_stops_before_the_fields() {
        #[derive(Debug)]
        #[allow(dead_code)]
        enum K {
            Unit,
            Tuple(u32),
            Fields { a: u32 },
        }
        assert_eq!(variant_name(&K::Unit), "Unit");
        assert_eq!(variant_name(&K::Tuple(3)), "Tuple");
        assert_eq!(variant_name(&K::Fields { a: 1 }), "Fields");
    }

    #[test]
    fn read_only_commands_keep_the_revision() {
        let mut h = SolidCraftHost::new("t");
        h.add_box_si(0.04, 0.04, 0.04, [0.0; 3], "new").unwrap();
        let first = h.features().first().map(|f| f.id).expect("a feature");
        let rev = h.revision;
        h.execute("timeline.inspect", json!({ "feature": first })).unwrap();
        assert_eq!(h.revision, rev, "inspection must not invalidate caches");
        h.execute("solid.box", json!({ "length": 10, "width": 10, "height": 10, "operation": "new" })).unwrap();
        assert_ne!(h.revision, rev, "a feature must bump the revision");
    }
}
