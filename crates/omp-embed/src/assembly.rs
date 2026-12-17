//! The assembly of a design as a multibody simulator needs it: which bodies each joint connects,
//! which bodies move as one piece, which stand still, and which joints drive each other.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use solidcraft_engine::Session;
use solidcraft_doc::joints::{self, Coupling, JointKind};
use solidcraft_doc::{IDENTITY, Mat, mat_mul};

use crate::host::{BodyTessSi, JointSummarySi, MM_TO_M};

/// Two bodies (by position in the body list) that keep their place relative to each other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoldSi {
    /// Distinct within the design and the same after a rebuild: occurrence ids and a number.
    pub key: String,
    pub body_a: usize,
    pub body_b: usize,
}

/// A value of one joint that follows a value of another: `b = ratio * a` in metres and radians,
/// counted from where the joints stand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MotionLinkSi {
    /// Position in the design's list of links.
    pub index: usize,
    /// `gear`, `rack_pinion`, `screw`, `cam` or `ratio`.
    pub kind: String,
    pub joint_a: u64,
    pub value_a: usize,
    pub joint_b: u64,
    pub value_b: usize,
    pub ratio: f64,
    /// One of the two gears is a ring gear.
    pub internal: bool,
}

/// What [`crate::SolidCraftHost::assembly_si`] returns.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AssemblySi {
    /// One entry per joint and placement of the component it sits in.
    pub joints: Vec<JointSummarySi>,
    /// The bodies each entry of `joints` connects; `None` is the ground.
    pub joint_bodies: Vec<(Option<usize>, Option<usize>)>,
    pub holds: Vec<HoldSi>,
    pub links: Vec<MotionLinkSi>,
    /// Per body: it stands still.
    pub grounded: Vec<bool>,
    /// What could not be carried over, for the user.
    pub notes: Vec<String>,
}

type Path = Vec<u64>;

/// The placement of `occ` that shares the longest start with `near`.
fn closest_path<'a>(paths: &'a [(u64, Path, Mat)], occ: u64, near: &[u64]) -> Option<&'a (u64, Path, Mat)> {
    let shared = |p: &Path| p.iter().zip(near).take_while(|(a, b)| a == b).count();
    let mut best: Option<(usize, &(u64, Path, Mat))> = None;
    for p in paths.iter().filter(|p| p.1.last() == Some(&occ)) {
        let n = shared(&p.1);
        if best.as_ref().is_none_or(|(m, _)| n > *m) {
            best = Some((n, p));
        }
    }
    best.map(|(_, p)| p)
}

fn unit(v: [f64; 3], or: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 1e-12 && n.is_finite() { v.map(|c| c / n) } else { or }
}

fn row(m: &Mat, i: usize) -> [f64; 3] {
    [m[i][0], m[i][1], m[i][2]]
}

/// The joints of the design with their frames where the parts stand. A joint inside a component
/// that is placed several times appears once per placement.
pub(crate) fn joints_si(session: &Session) -> Vec<JointSummarySi> {
    let doc = &session.doc;
    let state = session.model.state();
    let places = doc.placements();
    let occurrence = |id: u64| doc.occurrences.iter().find(|o| o.id == id);
    let component = |id: u64| occurrence(id).map_or(0, |o| o.component);
    let parent = |id: u64| occurrence(id).map_or(0, |o| o.parent);

    let mut out = Vec::new();
    for j in &doc.assembly.joints {
        let (oa, ob) = (j.a.occurrence, j.b.occurrence);
        let root = (0, Vec::new(), IDENTITY);
        let place_of = |occ: u64, near: &[u64]| if occ == 0 { Some(&root) } else { closest_path(&places, occ, near) };
        // both sides in the same component, or one side on the component the other sits in
        let local = oa != 0 && ob != 0 && (parent(oa) == parent(ob) || component(oa) == parent(ob) || component(ob) == parent(oa));
        let mut pairs: Vec<(&(u64, Path, Mat), &(u64, Path, Mat))> = Vec::new();
        if local {
            for b in places.iter().filter(|p| p.1.last() == Some(&ob)) {
                if let Some(a) = closest_path(&places, oa, &b.1) {
                    pairs.push((a, b));
                }
            }
        } else if let Some(b) = place_of(ob, &[])
            && let Some(a) = place_of(oa, &b.1)
        {
            pairs.push((a, b));
        }

        let frame_a = joints::resolve_origin(doc, &state, &j.a).ok();
        let frame_b = joints::resolve_origin(doc, &state, &j.b).ok();
        let q = |i: usize| j.values.get(i).copied().unwrap_or(0.0);
        let si = |i: usize| if j.kind.is_angle(i) { 1.0 } else { MM_TO_M };
        for (copy, (a, b)) in pairs.into_iter().enumerate() {
            let fa = mat_mul(&a.2, &frame_a.unwrap_or(IDENTITY));
            let fb = frame_b.map(|f| mat_mul(&b.2, &f));
            let (x, y, z) = (row(&fa, 0), row(&fa, 1), row(&fa, 2));
            let along = |dx: f64, dy: f64, dz: f64| [0, 1, 2].map(|k| (fa[3][k] + x[k] * dx + y[k] * dy + z[k] * dz) * MM_TO_M);
            let [ox, oy] = j.offset_xy;
            let at_b = fb.map(|f| row(&f, 3).map(|c| c * MM_TO_M));
            let origin_m = match j.kind {
                // turns about A's origin, B's being `offset` away from it
                JointKind::Ball => along(ox, oy, 0.0),
                JointKind::PinSlot => along(ox + q(1), oy, j.offset),
                // the point of B that rides on A
                JointKind::PointOnLine | JointKind::PointOnPlane | JointKind::LineOnPlane => at_b.unwrap_or_else(|| along(ox, oy, j.offset)),
                _ => along(ox, oy, j.offset),
            };
            let mut path_a = a.1.clone();
            path_a.extend(&j.a.inside);
            let mut path_b = b.1.clone();
            path_b.extend(&j.b.inside);
            out.push(JointSummarySi {
                id: j.id,
                name: j.name.clone(),
                kind: serde_json::to_value(j.kind)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_else(|| format!("{:?}", j.kind)),
                occ_a: oa,
                occ_b: ob,
                comp_a: component(j.a.part()),
                comp_b: component(j.b.part()),
                origin_m,
                axis: unit(z, [0.0, 0.0, 1.0]),
                limits: j.limits.iter().enumerate().map(|(i, l)| l.map(|(lo, hi)| (lo * si(i), hi * si(i)))).collect(),
                suppressed: j.suppressed,
                copy,
                axis_x: unit(x, [1.0, 0.0, 0.0]),
                axis_b: fb.map_or([0.0, 0.0, 1.0], |f| unit(row(&f, 2), [0.0, 0.0, 1.0])),
                values: (0..j.kind.dofs().len()).map(|i| q(i) * si(i)).collect(),
                path_a,
                path_b,
            });
        }
    }
    out
}

/// Bodies joined into pieces (union-find).
struct Pieces(Vec<usize>);

impl Pieces {
    fn of(&self, mut i: usize) -> usize {
        while let Some(&up) = self.0.get(i) {
            if up == i {
                break;
            }
            i = up;
        }
        i
    }
    /// False when the two were one piece already.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.of(a), self.of(b));
        if a == b {
            return false;
        }
        if let Some(slot) = self.0.get_mut(b) {
            *slot = a;
        }
        true
    }
}

/// Distance of `p` from the box around `b`.
fn box_distance(b: &BodyTessSi, p: [f64; 3]) -> f64 {
    (0..3).map(|k| (b.bbox_min_m[k] - p[k]).max(p[k] - b.bbox_max_m[k]).max(0.0).powi(2)).sum::<f64>().sqrt()
}

struct Tree<'a> {
    bodies: &'a [BodyTessSi],
    paths: Vec<Path>,
    /// Occurrences that a joint moves inside the component they sit in.
    moved: BTreeSet<Path>,
}

impl Tree<'_> {
    /// The body that stands for the occurrence at `path`: its own body nearest to `near`, or one of
    /// a part inside it, if possible one that does not move in it.
    fn body_of(&self, path: &[u64], near: Option<[f64; 3]>) -> Option<usize> {
        let own = self.bodies.iter().enumerate().filter(|(_, b)| b.path == path);
        let found = match near {
            Some(p) => own.min_by(|a, b| box_distance(a.1, p).total_cmp(&box_distance(b.1, p))),
            None => own.into_iter().next(),
        };
        if let Some((i, _)) = found {
            return Some(i);
        }
        if path.is_empty() {
            return None;
        }
        let inside = |p: &&Path| p.len() == path.len() + 1 && p.starts_with(path);
        let still = self.paths.iter().filter(inside).filter(|p| !self.moved.contains(*p));
        let moving = self.paths.iter().filter(inside).filter(|p| self.moved.contains(*p));
        still.chain(moving).find_map(|p| self.body_of(p, near))
    }
}

/// Which occurrences the joints of one component move in it. Of parts that joints connect with
/// each other only, the first stays.
fn moved_occurrences(session: &Session, paths: &[Path], joints: &[JointSummarySi]) -> BTreeSet<Path> {
    let doc = &session.doc;
    let stays = |p: &Path| {
        p.last().is_some_and(|id| {
            doc.occurrences.iter().any(|o| o.id == *id && o.grounded) || doc.rigid_group_holding(*id).is_some()
        })
    };
    let contexts: BTreeSet<&[u64]> = paths.iter().filter_map(|p| p.split_last().map(|(_, up)| up)).collect();
    let mut moved = BTreeSet::new();
    for context in contexts {
        // the occurrence of this context that `path` goes through; the context itself is its frame
        let member = |path: &[u64]| {
            (path.starts_with(context)).then(|| path.get(..context.len() + 1).unwrap_or(context).to_vec())
        };
        let mut next: BTreeMap<Path, Vec<Path>> = BTreeMap::new();
        for j in joints.iter().filter(|j| !j.suppressed) {
            match (member(&j.path_a), member(&j.path_b)) {
                (Some(a), Some(b)) if a != b => {
                    next.entry(a.clone()).or_default().push(b.clone());
                    next.entry(b).or_default().push(a);
                }
                // moved by a joint to something outside
                (None, Some(b)) if b.len() > context.len() && j.path_b.len() == b.len() && !stays(&b) => {
                    moved.insert(b);
                }
                _ => {}
            }
        }
        let mut seen: BTreeSet<Path> = BTreeSet::new();
        for start in paths.iter().filter(|p| p.len() == context.len() + 1 && p.starts_with(context)) {
            if !next.contains_key(start) || seen.contains(start) {
                continue;
            }
            let mut group = vec![start.clone()];
            seen.insert(start.clone());
            let mut at = 0;
            while let Some(p) = group.get(at).cloned() {
                at += 1;
                for n in next.get(&p).into_iter().flatten() {
                    if seen.insert(n.clone()) {
                        group.push(n.clone());
                    }
                }
            }
            let held = group.iter().any(|p| p.len() == context.len() || stays(p));
            for (k, p) in group.into_iter().enumerate() {
                if p.len() > context.len() && !stays(&p) && (held || k > 0 || context.is_empty()) {
                    moved.insert(p);
                }
            }
        }
    }
    moved
}

fn key(path: &[u64], k: usize) -> String {
    let ids: Vec<String> = path.iter().map(u64::to_string).collect();
    format!("{}_rigid_{k}", ids.join("_"))
}

pub(crate) fn assembly_si(session: &Session, bodies: &[BodyTessSi]) -> AssemblySi {
    let doc = &session.doc;
    let joints = joints_si(session);
    let mut paths: Vec<Path> = doc.placements().into_iter().map(|(_, p, _)| p).filter(|p| !p.is_empty()).collect();
    paths.sort_by_key(Vec::len);
    let moved = moved_occurrences(session, &paths, &joints);
    let tree = Tree { bodies, paths, moved };
    let mut out = AssemblySi::default();
    let mut pieces = Pieces((0..bodies.len()).collect());

    for path in &tree.paths {
        // the bodies of one part
        let own: Vec<usize> = (0..bodies.len()).filter(|&i| bodies.get(i).is_some_and(|b| &b.path == path)).collect();
        if let [first, others @ ..] = own.as_slice() {
            for (k, other) in others.iter().enumerate() {
                if pieces.join(*first, *other) {
                    out.holds.push(HoldSi { key: key(path, k + 1), body_a: *first, body_b: *other });
                }
            }
        }
        // a part that nothing moves in its sub-assembly goes along with it
        if path.len() > 1 && !tree.moved.contains(path) {
            let up = path.split_last().and_then(|(_, up)| tree.body_of(up, None));
            if let (Some(a), Some(b)) = (up, tree.body_of(path, None))
                && pieces.join(a, b)
            {
                out.holds.push(HoldSi { key: key(path, 0), body_a: a, body_b: b });
            }
        }
    }

    // what the design holds still: bodies outside all parts and the grounded parts
    let mut still: BTreeSet<usize> = BTreeSet::new();
    if bodies.len() > 1 {
        for o in doc.occurrences.iter().filter(|o| o.parent == 0 && o.grounded) {
            still.extend(tree.body_of(&[o.id], None).map(|i| pieces.of(i)));
        }
        if !doc.occurrences.is_empty() {
            still.extend((0..bodies.len()).filter(|&i| bodies.get(i).is_some_and(|b| b.path.is_empty())).map(|i| pieces.of(i)));
        }
        if still.is_empty() {
            still.insert(pieces.of(0));
        }
    }
    out.grounded = (0..bodies.len()).map(|i| still.contains(&pieces.of(i))).collect();

    for j in &joints {
        let side = |path: &[u64]| tree.body_of(path, Some(j.origin_m));
        let (a, b) = (side(&j.path_a), side(&j.path_b));
        if let (Some(a), Some(b)) = (a, b)
            && a != b
            && !j.suppressed
            && j.kind != "rigid"
            && pieces.of(a) == pieces.of(b)
        {
            let group = [&j.path_b, &j.path_a].into_iter().flatten().find_map(|id| doc.rigid_group_holding(*id));
            let held = group.and_then(|g| doc.components.iter().find(|c| c.id == g.component));
            out.notes.push(match held {
                Some(c) => format!("Joint '{}' cannot move: unlock the contents of '{}' in Design first.", j.name, c.name),
                None => format!("Joint '{}' cannot move: its two sides belong to one part.", j.name),
            });
        }
        out.joint_bodies.push((a, b));
    }

    for (index, l) in doc.assembly.links.iter().enumerate() {
        let joint = |id: u64| doc.assembly.joints.iter().find(|j| j.id == id);
        let (Some(a), Some(b)) = (joint(l.a), joint(l.b)) else { continue };
        if a.suppressed || b.suppressed {
            continue;
        }
        let (kind, internal) = match &l.coupling {
            _ if l.is_cam() => ("cam", false),
            Some(Coupling::Gear { internal, .. }) => ("gear", *internal),
            Some(Coupling::RackPinion { .. }) => ("rack_pinion", false),
            Some(Coupling::Screw { .. }) => ("screw", false),
            _ => ("ratio", false),
        };
        if kind == "cam" {
            out.notes.push(format!("The cam between '{}' and '{}' was not carried over.", a.name, b.name));
            continue;
        }
        let si = |angle: bool| if angle { 1.0 } else { MM_TO_M };
        out.links.push(MotionLinkSi {
            index,
            kind: kind.into(),
            joint_a: l.a,
            value_a: l.ia,
            joint_b: l.b,
            value_b: l.ib,
            ratio: l.ratio * si(b.kind.is_angle(l.ib)) / si(a.kind.is_angle(l.ia)),
            internal,
        });
    }
    out.joints = joints;
    out
}
