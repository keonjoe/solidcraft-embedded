//! Embedded SolidCraft CAD session host (`SolidCraftHost`).
//!
//! Wraps a real [`solidcraft_engine::Session`] (backed by `solidcore` NURBS/B-rep kernel,
//! `solidcraft-sketch`, `solidcraft-doc`, and `solidcraft-io`) and exposes SI-unit (`m`, `m^2`,
//! `m^3`, `kg·m^2`) geometry, topology, parameters, joints, and file I/O for OpenMultiPhysics.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solidcraft_doc::Document;
use solidcraft_engine::{Session, command_specs};

/// Millimetres to metres (SolidCraft internal length unit is `mm`; OMP is SI `m`).
pub const MM_TO_M: f64 = 1.0e-3;
pub const M_TO_MM: f64 = 1.0e3;

/// Summary of one SolidCraft user/model parameter.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParamSummary {
    pub name: String,
    pub expression: String,
    pub unit: String,
    pub value_mm: f64,
    pub value_si: f64,
    pub comment: String,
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
    pub origin_m: [f64; 3],
    pub axis: [f64; 3],
    pub limits: Vec<Option<(f64, f64)>>,
    pub suppressed: bool,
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

/// Evaluated SolidCraft B-rep body converted to SI metres (`m`, `m^2`, `m^3`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyTessSi {
    pub name: String,
    pub feature_id: u64,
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
        let mut doc = Document::new(name);
        doc.units = "mm".to_string();
        let mut session = Session::new(doc);
        session.model_focus = true;
        Self {
            session,
            last_error: None,
            last_output: None,
            revision: 1,
        }
    }

    /// Load a SolidCraft design from serialized JSON document text.
    pub fn from_design_json(json_str: &str) -> Result<Self, String> {
        let doc: Document = serde_json::from_str(json_str).map_err(|e| format!("invalid design JSON: {e}"))?;
        let mut session = Session::new(doc);
        session.model_focus = true;
        session.model.evaluate(&session.doc);
        Ok(Self {
            session,
            last_error: None,
            last_output: Some("Loaded design file".into()),
            revision: 1,
        })
    }

    /// Serialize the current SolidCraft document to JSON.
    pub fn to_design_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self.session.doc.as_ref()).map_err(|e| format!("serialize design document: {e}"))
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
        let defs: Vec<solidcraft_doc::expr::ParamDef> = self
            .session
            .doc
            .params
            .iter()
            .map(|p| solidcraft_doc::expr::ParamDef {
                name: p.name.clone(),
                expr: p.expr.clone(),
                unit: p.unit.clone(),
            })
            .collect();
        let (env, _) = solidcraft_doc::expr::eval_params(&defs, 1.0);
        let mut out = Vec::with_capacity(self.session.doc.params.len());
        for p in &self.session.doc.params {
            let val_mm = env
                .get(&p.name)
                .map(|&v| solidcraft_doc::expr::reported_value(v))
                .unwrap_or_else(|| p.expr.trim().parse::<f64>().unwrap_or(0.0));
            let unit = if p.unit.is_empty() { "mm".to_string() } else { p.unit.clone() };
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
            });
        }
        out
    }

    /// List features on the parametric timeline.
    pub fn features(&self) -> Vec<FeatureSummary> {
        let marker = self.session.doc.marker;
        let results = &self.session.model.results;
        self.session
            .doc
            .features
            .iter()
            .enumerate()
            .map(|(idx, f)| {
                let rolled_back = marker.is_some_and(|m| idx >= m);
                let has_error = results.get(idx).is_some_and(|r| r.error.is_some());
                FeatureSummary {
                    index: idx,
                    id: f.id,
                    name: f.name.clone(),
                    kind: variant_name(&f.kind),
                    suppressed: f.suppressed,
                    rolled_back,
                    has_error,
                }
            })
            .collect()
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
        self.session
            .doc
            .components
            .iter()
            .map(|c| ComponentSummary {
                id: c.id,
                name: c.name.clone(),
                parent: c.parent,
            })
            .collect()
    }

    /// List SolidCraft assembly joints converted to SI units (`m` / `rad`).
    pub fn joints_si(&self) -> Vec<JointSummarySi> {
        self.session
            .doc
            .assembly
            .joints
            .iter()
            .map(|j| {
                let kind_str = serde_json::to_value(j.kind)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_else(|| format!("{:?}", j.kind));
                let occ_a = j.a.occurrences().next().unwrap_or(0);
                let occ_b = j.b.occurrences().next().unwrap_or(0);
                // Extract origin from offset_xy/offset in mm -> m; full world joint frames are resolved
                // by SolidCraft occurrence placements during conversion.
                let origin_m = [j.offset_xy[0] * MM_TO_M, j.offset_xy[1] * MM_TO_M, j.offset * MM_TO_M];
                JointSummarySi {
                    id: j.id,
                    name: j.name.clone(),
                    kind: kind_str,
                    occ_a,
                    occ_b,
                    origin_m,
                    axis: [0.0, 0.0, 1.0],
                    limits: j.limits.clone(),
                    suppressed: j.suppressed,
                }
            })
            .collect()
    }

    /// Evaluate and extract all visible solid/surface bodies in SI metres (`m`, `m^2`, `m^3`).
    pub fn bodies_si(&mut self) -> Vec<BodyTessSi> {
        self.session.model.evaluate(&self.session.doc);
        let state = self.session.model.state();
        let mut out = Vec::with_capacity(state.bodies.len());
        for body in &state.bodies {
            let mesh = body.mesh();
            let verts_m: Vec<[f64; 3]> = mesh
                .positions
                .iter()
                .map(|v| [v.x * MM_TO_M, v.y * MM_TO_M, v.z * MM_TO_M])
                .collect();
            let normals: Vec<[f64; 3]> = mesh.normals.iter().map(|n| [n.x, n.y, n.z]).collect();
            let edges_m: Vec<Vec<[f64; 3]>> = mesh
                .edges
                .iter()
                .map(|poly| poly.iter().map(|v| [v.x * MM_TO_M, v.y * MM_TO_M, v.z * MM_TO_M]).collect())
                .collect();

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

            let (tri_vol, tri_area, tri_com, inertia_unit_m5) =
                triangle_mass_properties_unit_density(&verts_m, &mesh.triangles, centroid_m);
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

            out.push(BodyTessSi {
                name: body.name.clone(),
                feature_id: body.feature,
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
            });
        }
        out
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
fn triangle_mass_properties_unit_density(
    verts: &[[f64; 3]],
    tris: &[[u32; 3]],
    ref_centroid: [f64; 3],
) -> (f64, f64, [f64; 3], [f64; 6]) {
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

        let det = p0[0] * (p1[1] * p2[2] - p1[2] * p2[1])
            - p0[1] * (p1[0] * p2[2] - p1[2] * p2[0])
            + p0[2] * (p1[0] * p2[1] - p1[1] * p2[0]);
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

    /// The `timeline.reorder` position for a drop on slot `slot` of the step at index `from`,
    /// as the host application computes it: the drop slot counts the gap before step `slot`,
    /// and the moved step leaves its own place first.
    fn reorder_position(from: usize, slot: usize, len: usize) -> usize {
        (if slot > from { slot - 1 } else { slot }).min(len.saturating_sub(1))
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
                    h.execute("timeline.reorder", json!({ "feature": before[from], "position": pos })).unwrap_or_else(|e| panic!("from {from} slot {slot} position {pos}: {e}"));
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
