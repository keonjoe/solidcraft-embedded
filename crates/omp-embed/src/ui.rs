//! Embedded CAD egui user interface components:
//! - CAD top ribbon (`solidcraft_ui_kit::ribbon::tabs` + `ribbon::show` +
//!   expandable section dropdown menus via `solidcraft_ui_kit::Menu::popup`)
//! - CAD keyboard shortcuts (`S`, `L`, `R`, `C`, `D`, `E`, `V`, `F`, `H`, `J`, `M`,
//!   `P`, `I`, `Ctrl+Z`, `Ctrl+Y`, `Delete`, `Escape`, `F6`, `1`..`7`, `Shift+K` command palette)
//! - Bottom feature timeline (`solidcraft_ui_kit::history_bar::strip`)
//! - Searchable CAD command palette (`solidcraft_engine::command_specs()`)

use egui::{Color32, Key, Modifiers, Rect, Sense, pos2, vec2};
use solidcraft_theme::{TabAccent, Tokens};
use solidcraft_ui_kit::history_bar::{
    self, Bar as HistoryBar, Contents as HistoryContents, Step as HistoryStep, StepState, Strip as HistoryStrip,
};
use solidcraft_ui_kit::ribbon::{
    self, BUTTON_MIN_WIDTH, Button, ButtonSize, GROUP_HEIGHT, Group, Handles, Row, TAB_ROW_HEIGHT,
    Tab, TabAction, TabHandles, Tabs,
};
use solidcraft_ui_kit::{Item, Menu, MenuAnchor, StatusTip};

use crate::host::SolidCraftHost;
use crate::icons::install_embed_look;

/// Standard CAD viewport camera shortcuts (matching SolidCraft navigation keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewShortcut {
    HomeIso,
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    FitAll,
}

/// Viewport entity selection filter toggles (exposed in `VIEW / SELECT`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectionFilters {
    pub bodies: bool,
    pub faces: bool,
    pub edges: bool,
    pub vertices: bool,
    pub sketches: bool,
    pub construction: bool,
}

impl Default for SelectionFilters {
    fn default() -> Self {
        Self {
            bodies: true,
            faces: true,
            edges: true,
            vertices: false,
            sketches: true,
            construction: true,
        }
    }
}

impl SelectionFilters {
    /// Toggle a filter by its command id (`select.filter.*`). Returns `(label, new_state)` if matched.
    pub fn toggle(&mut self, id: &str) -> Option<(&'static str, bool)> {
        let (lbl, slot) = match id {
            "select.filter.bodies" => ("Bodies", &mut self.bodies),
            "select.filter.faces" => ("Faces", &mut self.faces),
            "select.filter.edges" => ("Edges", &mut self.edges),
            "select.filter.vertices" => ("Vertices", &mut self.vertices),
            "select.filter.sketches" => ("Sketches", &mut self.sketches),
            "select.filter.construction" => ("Construction", &mut self.construction),
            _ => return None,
        };
        *slot = !*slot;
        Some((lbl, *slot))
    }

    pub fn is_on(&self, id: &str) -> bool {
        match id {
            "select.filter.bodies" => self.bodies,
            "select.filter.faces" => self.faces,
            "select.filter.edges" => self.edges,
            "select.filter.vertices" => self.vertices,
            "select.filter.sketches" => self.sketches,
            "select.filter.construction" => self.construction,
            _ => false,
        }
    }
}

/// Actions emitted by the embedded SolidCraft ribbon, timeline, command palette, and shortcuts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SolidCraftAction {
    /// Run a SolidCraft or OMP-physics command by dotted id (e.g. `"sketch.create"`,
    /// `"solid.extrude"`, `"material.assign"`).
    Command(String),
    /// Roll parametric timeline marker (`Some(idx)` or `None` for end).
    TimelineRoll(Option<usize>),
    /// Step timeline backward / forward.
    TimelineStepBack,
    TimelineStepForward,
    /// Open or toggle the searchable command palette.
    TogglePalette,
    /// Camera orientation shortcut.
    View(ViewShortcut),
    /// Switch active ribbon tab.
    SelectTab(String),
    /// A timeline step was clicked (select it).
    FeatureSelect(u64),
    /// A timeline step was double-clicked (edit it).
    FeatureEdit(u64),
    /// A timeline step was dropped on a new slot (reorder).
    FeatureReorder { id: u64, slot: usize },
}

/// Persistent UI state for the embedded SolidCraft top ribbon, timeline, and command palette.
#[derive(Clone, Debug)]
pub struct SolidCraftRibbonState {
    /// Active top ribbon tab (`"MODEL"`, `"SURFACE"`, `"ASSEMBLE"`, `"INSERT"`, `"INSPECT"`,
    /// `"MANAGE"`, `"VIEW"`, `"SKETCH"`).
    pub active_tab: String,
    /// Tab to return to after exiting a contextual sketch.
    pub return_tab: String,
    /// Currently open tool/command id shown pressed on the ribbon.
    pub active_tool: Option<String>,
    /// Show text labels under ribbon icons.
    pub show_labels: bool,
    /// Command palette visibility and search query.
    pub palette_open: bool,
    pub palette_query: String,
    /// Last keyboard shortcut triggered (displayed in status HUD).
    pub last_shortcut: Option<String>,
    /// Timeline step (feature id) shown selected.
    pub selected_feature: Option<u64>,
    /// Timeline step whose context menu was requested, and where (screen points).
    pub timeline_menu: Option<(u64, egui::Pos2)>,
    /// Key of the ribbon section whose dropdown menu is currently open.
    pub open_section: Option<String>,
    /// Whether `open_section` was opened on this frame (suppresses immediate click-away dismissal).
    pub section_just_opened: bool,
    /// Viewport selection filter toggles (`VIEW / SELECT`).
    pub select_filters: SelectionFilters,
}

impl Default for SolidCraftRibbonState {
    fn default() -> Self {
        Self {
            active_tab: "MODEL".to_string(),
            return_tab: "MODEL".to_string(),
            active_tool: None,
            show_labels: true,
            palette_open: false,
            palette_query: String::new(),
            last_shortcut: None,
            selected_feature: None,
            timeline_menu: None,
            open_section: None,
            section_just_opened: false,
            select_filters: SelectionFilters::default(),
        }
    }
}

/// Synchronize `solidcraft_theme::Tokens` with the host application's dark/light mode and ensure
/// original icons & glyphs are installed.
pub fn sync_theme(is_dark: bool) {
    install_embed_look();
    solidcraft_theme::set_dark(is_dark);
}

fn tab_accent(t: &Tokens, tab: &str) -> TabAccent {
    let is_dark = t.panel.r() < 128;
    let color = match tab {
        "SKETCH" => Color32::from_rgb(34, 197, 94),
        "MODEL" => t.accent,
        "SURFACE" => Color32::from_rgb(249, 115, 22),
        "ASSEMBLE" => Color32::from_rgb(245, 158, 11),
        "INSERT" => Color32::from_rgb(20, 184, 166),
        "INSPECT" => Color32::from_rgb(168, 85, 247),
        "MANAGE" => Color32::from_rgb(59, 130, 246),
        "VIEW" => Color32::from_rgb(14, 165, 233),
        _ => t.accent,
    };
    let soft = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), if is_dark { 46 } else { 32 });
    TabAccent { color, soft, ink: if is_dark { Color32::WHITE } else { color } }
}

// =================================================================================================
// Canonical SolidCraft Ribbon Layout Data (from `solidcraft/docs/ribbon-layout.md`)
// =================================================================================================

#[derive(Clone, Copy)]
struct BtnDef {
    id: &'static str,
    label: &'static str,
    icon: &'static str,
}

#[derive(Clone, Copy)]
struct SectionDef {
    key: &'static str,
    name: &'static str,
    label: &'static str,
    tip: &'static str,
    icon: &'static str,
    promoted: &'static [BtnDef],
    cells: &'static [BtnDef],
    commands: &'static [&'static str],
    exit: bool,
}

const fn b(id: &'static str, label: &'static str, icon: &'static str) -> BtnDef {
    BtnDef { id, label, icon }
}

const MODEL_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "MODEL:SKETCH",
        name: "Sketch",
        label: "SKETCH",
        tip: "Create and edit 2D & 3D sketches",
        icon: "sketch",
        promoted: &[b("sketch.create", "Sketch", "sketch")],
        cells: &[],
        commands: &[
            "sketch.create",
            "sketch.create3d",
            "sketch.edit",
            "sketch.line3d",
            "sketch.arc3d",
            "sketch.spline3d",
            "sketch.spline3d.control_point",
            "sketch.blend_curve3d",
            "sketch.point3d",
        ],
        exit: false,
    },
    SectionDef {
        key: "MODEL:CREATE",
        name: "Create",
        label: "CREATE",
        tip: "Extrude, Revolve, Hole, Sweep, Loft, Primitives & Plastic features",
        icon: "extrude",
        promoted: &[
            b("solid.extrude", "Extrude", "extrude"),
            b("solid.revolve", "Revolve", "revolve"),
            b("solid.hole", "Hole", "hole"),
        ],
        cells: &[],
        commands: &[
            "solid.extrude",
            "solid.revolve",
            "solid.hole",
            "solid.sweep",
            "solid.loft",
            "solid.box",
            "solid.cylinder",
            "solid.sphere",
            "solid.torus",
            "solid.cone",
            "solid.pipe",
            "solid.bounding_solid",
            "solid.thread",
            "solid.boundary_fill",
            "solid.coil",
            "solid.rib",
            "solid.web",
            "solid.emboss",
            "plastic.boss",
            "plastic.lip",
            "plastic.snap_fit",
            "plastic.rest",
        ],
        exit: false,
    },
    SectionDef {
        key: "MODEL:MODIFY",
        name: "Modify",
        label: "MODIFY",
        tip: "Fillet, Chamfer, Shell, Press Pull, Combine, Scale, Split & Remove",
        icon: "fillet",
        promoted: &[
            b("solid.fillet", "Fillet", "fillet"),
            b("solid.chamfer", "Chamfer", "chamfer"),
            b("solid.shell", "Shell", "shell"),
            b("solid.press_pull", "Press Pull", "press_pull"),
        ],
        cells: &[],
        commands: &[
            "solid.fillet",
            "solid.chamfer",
            "solid.vertex_chamfer",
            "solid.shell",
            "solid.press_pull",
            "sheet.convert",
            "solid.combine",
            "solid.scale",
            "solid.offset_face",
            "solid.draft",
            "solid.split_face",
            "solid.split_body",
            "solid.replace_face",
            "solid.remove",
            "timeline.delete",
            "face.delete",
        ],
        exit: false,
    },
    SectionDef {
        key: "MODEL:ARRANGE",
        name: "Arrange",
        label: "ARRANGE",
        tip: "Move, Mirror, Align & Patterns",
        icon: "move",
        promoted: &[
            b("solid.move", "Move", "move"),
            b("solid.mirror", "Mirror", "mirror"),
            b("solid.pattern.rectangular", "Pattern", "pattern"),
        ],
        cells: &[],
        commands: &[
            "solid.move",
            "solid.mirror",
            "solid.pattern.rectangular",
            "solid.align",
            "solid.pattern.circular",
            "solid.pattern.path",
        ],
        exit: false,
    },
    SectionDef {
        key: "MODEL:CONFIGURE",
        name: "Configure",
        label: "CONFIGURE",
        tip: "Parameters and Configuration Table",
        icon: "params",
        promoted: &[
            b("parameters.change", "Parameters", "params"),
            b("config.table", "Config Table", "table"),
        ],
        cells: &[],
        commands: &["parameters.change", "config.table", "config.configure"],
        exit: false,
    },
    SectionDef {
        key: "MODEL:CONSTRUCT",
        name: "Construct",
        label: "CONSTRUCT",
        tip: "Construction Planes, Axes and Points",
        icon: "plane",
        promoted: &[b("construct.plane.offset", "Offset Plane", "plane")],
        cells: &[],
        commands: &[
            "construct.plane.offset",
            "construct.plane.at_angle",
            "construct.axis.through_cylinder",
            "construct.axis.normal_to_face",
            "construct.axis.two_planes",
            "construct.axis.two_points",
            "construct.axis.edge",
            "construct.point.vertex",
            "construct.point.two_edges",
            "construct.point.three_planes",
            "construct.point.center",
            "construct.point.edge_plane",
            "construct.point.along_path",
            "construct.plane.midplane",
            "construct.plane.two_edges",
            "construct.plane.three_points",
            "construct.plane.tangent",
            "construct.plane.along_path",
            "construct.plane.perpendicular",
        ],
        exit: false,
    },
];

const SURFACE_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "SURFACE:SKETCH",
        name: "Sketch",
        label: "SKETCH",
        tip: "Create a 2D sketch",
        icon: "sketch",
        promoted: &[b("sketch.create", "Sketch", "sketch")],
        cells: &[],
        commands: &["sketch.create"],
        exit: false,
    },
    SectionDef {
        key: "SURFACE:CREATE",
        name: "Create",
        label: "CREATE",
        tip: "Create surface bodies",
        icon: "surface",
        promoted: &[
            b("surface.extrude", "Extrude", "extrude"),
            b("surface.revolve", "Revolve", "revolve"),
            b("surface.sweep", "Sweep", "sweep"),
            b("surface.loft", "Loft", "loft"),
        ],
        cells: &[],
        commands: &[
            "surface.extrude",
            "surface.revolve",
            "surface.sweep",
            "surface.loft",
            "surface.boundary",
            "surface.patch",
            "surface.offset",
            "surface.midsurface",
            "surface.ruled",
            "surface.blend",
        ],
        exit: false,
    },
    SectionDef {
        key: "SURFACE:EDIT",
        name: "Edit",
        label: "EDIT",
        tip: "Trim, Extend, Stitch, Reverse Normal & Surface Fillet",
        icon: "trim",
        promoted: &[
            b("surface.trim", "Trim", "trim"),
            b("surface.untrim", "Untrim", "surface"),
            b("surface.extend", "Extend", "extend"),
            b("surface.stitch", "Stitch", "combine"),
        ],
        cells: &[],
        commands: &[
            "surface.trim",
            "surface.untrim",
            "surface.extend",
            "surface.stitch",
            "surface.unstitch",
            "surface.reverse_normal",
            "surface.fair",
            "surface.fillet",
            "surface.chamfer",
            "surface.match",
        ],
        exit: false,
    },
    SectionDef {
        key: "SURFACE:CONVERT",
        name: "Convert",
        label: "CONVERT",
        tip: "Thicken surface to solid or convert mesh",
        icon: "shell",
        promoted: &[
            b("surface.thicken", "Thicken", "shell"),
            b("mesh.convert", "Convert Mesh", "mesh"),
        ],
        cells: &[],
        commands: &["surface.thicken", "mesh.convert"],
        exit: false,
    },
];

const ASSEMBLE_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "ASSEMBLE:COMPONENTS",
        name: "Components",
        label: "COMPONENTS",
        tip: "Create and insert assembly components",
        icon: "component",
        promoted: &[
            b("component.create", "New Comp", "component"),
            b("component.from_bodies", "From Bodies", "box"),
            b("component.insert_design", "Insert Design", "import"),
            b("parts.library", "Library", "library"),
        ],
        cells: &[],
        commands: &[
            "component.create",
            "component.from_bodies",
            "component.insert_design",
            "parts.library",
        ],
        exit: false,
    },
    SectionDef {
        key: "ASSEMBLE:JOINTS",
        name: "Joints",
        label: "JOINTS",
        tip: "Kinematic joints, origins, rigid groups & mechanical links",
        icon: "joint",
        promoted: &[
            b("joint.create", "Joint", "joint"),
            b("joint.as_built", "As-Built", "as_built"),
            b("joint.origin", "Joint Origin", "origin"),
            b("joint.rigid_group", "Rigid Group", "rigid_group"),
        ],
        cells: &[],
        commands: &[
            "joint.create",
            "joint.as_built",
            "joint.origin",
            "joint.rigid_group",
            "assembly.constraint.create",
            "joint.limits",
            "joint.gear",
            "joint.rack_pinion",
            "joint.screw",
            "joint.cam",
            "joint.reach",
        ],
        exit: false,
    },
    SectionDef {
        key: "ASSEMBLE:POSITION",
        name: "Position",
        label: "POSITION",
        tip: "Ground occurrences, capture or revert component positions",
        icon: "ground",
        promoted: &[
            b("occurrence.ground", "Ground", "ground"),
            b("component.capture_position", "Capture Pos", "origin"),
            b("component.revert_position", "Revert Pos", "undo"),
        ],
        cells: &[],
        commands: &[
            "occurrence.ground",
            "component.capture_position",
            "component.revert_position",
        ],
        exit: false,
    },
    SectionDef {
        key: "ASSEMBLE:MOTION",
        name: "Motion",
        label: "MOTION",
        tip: "Drive joints, motion links, motion study & exploded views",
        icon: "motion",
        promoted: &[
            b("joint.drive", "Drive Joint", "motion"),
            b("joint.motion_link", "Motion Link", "link"),
            b("motion.study", "Motion Study", "physics"),
            b("motion.trace", "Trace", "arc"),
        ],
        cells: &[],
        commands: &[
            "joint.drive",
            "joint.motion_link",
            "motion.study",
            "motion.trace",
            "explode.create",
        ],
        exit: false,
    },
    SectionDef {
        key: "ASSEMBLE:CONTACT",
        name: "Contact",
        label: "CONTACT",
        tip: "Contact sets and collision checks",
        icon: "contact",
        promoted: &[
            b("contact.enable_sets", "Contact Sets", "contact"),
            b("contact.check", "Check Contact", "measure"),
        ],
        cells: &[],
        commands: &[
            "contact.enable_sets",
            "contact.check",
            "contact.enable_all",
            "contact.disable_all",
            "contact.create",
            "contact.edit",
            "contact.list",
        ],
        exit: false,
    },
];

const INSERT_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "INSERT:FILES",
        name: "Files",
        label: "FILES",
        tip: "Insert STEP, Mesh, Design or Save As Mesh",
        icon: "import",
        promoted: &[
            b("file.insert_step", "Insert STEP", "import"),
            b("file.insert_mesh", "Insert Mesh", "mesh"),
            b("component.insert_design", "Insert Design", "component"),
        ],
        cells: &[],
        commands: &[
            "file.insert_step",
            "file.insert_mesh",
            "component.insert_design",
            "file.save_mesh",
        ],
        exit: false,
    },
    SectionDef {
        key: "INSERT:IMAGES",
        name: "Images",
        label: "IMAGES",
        tip: "Insert reference canvases and decals",
        icon: "image",
        promoted: &[
            b("canvas.insert", "Canvas", "image"),
            b("canvas.decal", "Decal", "image"),
            b("canvas.edit", "Calibrate", "measure"),
        ],
        cells: &[],
        commands: &["canvas.insert", "canvas.decal", "canvas.edit"],
        exit: false,
    },
    SectionDef {
        key: "INSERT:2D",
        name: "2D",
        label: "2D",
        tip: "Insert DXF or SVG into a sketch",
        icon: "sketch",
        promoted: &[
            b("sketch.insert_dxf", "Insert DXF", "import"),
            b("sketch.insert_svg", "Insert SVG", "import"),
        ],
        cells: &[],
        commands: &["sketch.insert_dxf", "sketch.insert_svg"],
        exit: false,
    },
    SectionDef {
        key: "INSERT:LIBRARY",
        name: "Library",
        label: "LIBRARY",
        tip: "Standard fasteners, gears, pulleys & parts library",
        icon: "library",
        promoted: &[
            b("parts.fastener", "Fastener", "hole"),
            b("parts.library", "Parts Library", "library"),
            b("parts.resize", "Resize Part", "scale"),
        ],
        cells: &[],
        commands: &[
            "parts.fastener",
            "parts.library",
            "parts.resize",
            "gear.insert",
            "parts.insert",
            "gear.edit",
            "pulley.insert",
        ],
        exit: false,
    },
    SectionDef {
        key: "INSERT:LINKS",
        name: "Links",
        label: "LINKS",
        tip: "Manage external component links",
        icon: "link",
        promoted: &[
            b("component.update_links", "Update Links", "link"),
            b("component.break_link", "Break Link", "trim"),
        ],
        cells: &[],
        commands: &["component.update_links", "component.break_link"],
        exit: false,
    },
];

const INSPECT_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "INSPECT:MEASURE",
        name: "Measure",
        label: "MEASURE",
        tip: "Measure distances, Center of Mass & Physical Properties",
        icon: "measure",
        promoted: &[
            b("inspect.measure", "Measure", "measure"),
            b("inspect.center_of_mass", "Center of Mass", "origin"),
            b("component.properties", "Properties", "table"),
        ],
        cells: &[],
        commands: &[
            "inspect.measure",
            "inspect.center_of_mass",
            "component.properties",
        ],
        exit: false,
    },
    SectionDef {
        key: "INSPECT:SECTION",
        name: "Section",
        label: "SECTION",
        tip: "Section analysis plane",
        icon: "section",
        promoted: &[b("inspect.section", "Section", "section")],
        cells: &[],
        commands: &["inspect.section"],
        exit: false,
    },
    SectionDef {
        key: "INSPECT:CHECK",
        name: "Check",
        label: "CHECK",
        tip: "Interference, Draft, Accessibility, Contact & Compare",
        icon: "interference",
        promoted: &[
            b("inspect.interference", "Interference", "interference"),
            b("inspect.draft", "Draft", "draft"),
            b("inspect.accessibility", "Accessibility", "eye"),
            b("contact.check", "Contact", "contact"),
        ],
        cells: &[],
        commands: &[
            "inspect.interference",
            "inspect.draft",
            "inspect.accessibility",
            "contact.check",
            "inspect.compare",
        ],
        exit: false,
    },
    SectionDef {
        key: "INSPECT:SURFACE QUALITY",
        name: "Surface Quality",
        label: "SURFACE QUALITY",
        tip: "Zebra stripes, Curvature maps, Isocurves & Continuity",
        icon: "zebra",
        promoted: &[
            b("inspect.zebra", "Zebra", "zebra"),
            b("inspect.curvature_map", "Curvature Map", "curvature"),
            b("inspect.curvature_comb", "Curvature Comb", "curvature"),
            b("inspect.isocurve", "Isocurve", "surface"),
        ],
        cells: &[],
        commands: &[
            "inspect.zebra",
            "inspect.curvature_map",
            "inspect.curvature_comb",
            "inspect.isocurve",
            "inspect.minimum_radius",
            "inspect.environment_map",
            "inspect.continuity",
        ],
        exit: false,
    },
    SectionDef {
        key: "INSPECT:HISTORY",
        name: "History",
        label: "HISTORY",
        tip: "Feature dependents and document inspection",
        icon: "table",
        promoted: &[
            b("timeline.dependents", "Dependents", "link"),
            b("document.inspect", "Inspect Doc", "table"),
        ],
        cells: &[],
        commands: &["timeline.dependents", "document.inspect"],
        exit: false,
    },
];

const MANAGE_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "MANAGE:PARAMETERS",
        name: "Parameters",
        label: "PARAMETERS",
        tip: "Parametric expressions, dependency graph, import & export",
        icon: "params",
        promoted: &[
            b("parameters.change", "Change Params", "params"),
            b("parameters.graph", "Param Graph", "link"),
        ],
        cells: &[],
        commands: &[
            "parameters.change",
            "parameters.graph",
            "parameters.move",
            "parameters.import",
            "parameters.export",
        ],
        exit: false,
    },
    SectionDef {
        key: "MANAGE:CONFIGURATIONS",
        name: "Configurations",
        label: "CONFIGURATIONS",
        tip: "Configuration table, rules and preview",
        icon: "config",
        promoted: &[
            b("config.table", "Config Table", "table"),
            b("config.configure", "Configure", "config"),
        ],
        cells: &[],
        commands: &[
            "config.table",
            "config.configure",
            "config.rules",
            "config.preview",
        ],
        exit: false,
    },
    SectionDef {
        key: "MANAGE:MATERIALS",
        name: "Materials",
        label: "MATERIALS",
        tip: "OMP Unified Materials library, appearance & validation",
        icon: "material",
        promoted: &[
            b("material.assign", "Material", "material"),
            b("appearance.assign", "Appearance", "appearance"),
        ],
        cells: &[],
        commands: &[
            "material.assign",
            "appearance.assign",
            "material.properties.validate",
            "library.inspect",
            "library.export",
            "library.apply",
        ],
        exit: false,
    },
];

const VIEW_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "VIEW:VIEWS",
        name: "Views",
        label: "VIEWS",
        tip: "Named camera views and viewport navigation",
        icon: "view",
        promoted: &[
            b("view.apply", "Apply View", "view"),
            b("view.save", "Save View", "view"),
        ],
        cells: &[],
        commands: &[
            "view.apply",
            "view.save",
            "view.rename",
            "view.delete",
            "view.list",
            "view.navigate",
        ],
        exit: false,
    },
    SectionDef {
        key: "VIEW:SELECT",
        name: "Select",
        label: "SELECT",
        tip: "Toggle selectable entity kinds in the 3D viewport",
        icon: "select",
        promoted: &[
            b("select.filter.bodies", "Bodies", "box"),
            b("select.filter.faces", "Faces", "surface"),
            b("select.filter.edges", "Edges", "line"),
            b("select.filter.vertices", "Vertices", "point"),
            b("select.filter.sketches", "Sketches", "sketch"),
            b("select.filter.construction", "Construct", "plane"),
        ],
        cells: &[],
        commands: &[
            "select.filter.bodies",
            "select.filter.faces",
            "select.filter.edges",
            "select.filter.vertices",
            "select.filter.sketches",
            "select.filter.construction",
        ],
        exit: false,
    },
];

const SKETCH_SECTIONS: &[SectionDef] = &[
    SectionDef {
        key: "SKETCH:CREATE",
        name: "Create",
        label: "CREATE",
        tip: "2D sketch curves: Line, Rectangle, Circle, Arc, Polygon, Slot, Spline, Text",
        icon: "sketch",
        promoted: &[
            b("sketch.line", "Line", "line"),
            b("sketch.rectangle.two_point", "Rectangle", "rect"),
            b("sketch.circle.center", "Circle", "circle"),
            b("sketch.arc.three_point", "Arc", "arc"),
        ],
        cells: &[],
        commands: &[
            "sketch.line",
            "sketch.rectangle.two_point",
            "sketch.circle.center",
            "sketch.arc.three_point",
            "sketch.infinite",
            "sketch.rectangle.three_point",
            "sketch.rectangle.rounded",
            "sketch.rectangle.center",
            "sketch.circle.two_point",
            "sketch.circle.three_point",
            "sketch.arc.center_point",
            "sketch.polygon.inscribed",
            "sketch.polygon.circumscribed",
            "sketch.polygon.edge",
            "sketch.slot.center_to_center",
            "sketch.slot.overall",
            "sketch.point",
            "sketch.line.midpoint",
            "sketch.arc.tangent",
            "sketch.circle.two_tangent",
            "sketch.circle.three_tangent",
            "sketch.slot.center_point",
            "sketch.slot.arc_three_point",
            "sketch.slot.arc_center",
            "sketch.ellipse",
            "sketch.spline.fit_point",
            "sketch.spline.control_point",
            "sketch.spline.control_point_5",
            "sketch.conic",
            "sketch.centerline",
            "sketch.text",
            "sketch.equation_curve",
        ],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:MODIFY",
        name: "Modify",
        label: "MODIFY",
        tip: "Trim, Offset, Fillet, Chamfer, Extend, Break, Scale & Move",
        icon: "trim",
        promoted: &[
            b("sketch.trim", "Trim", "trim"),
            b("sketch.offset", "Offset", "offset"),
            b("sketch.fillet", "Fillet", "fillet"),
        ],
        cells: &[],
        commands: &[
            "sketch.trim",
            "sketch.offset",
            "sketch.fillet",
            "sketch.copy",
            "sketch.cut",
            "sketch.paste",
            "sketch.blend_curve",
            "sketch.chamfer.equal_distance",
            "sketch.chamfer.distance_angle",
            "sketch.chamfer.two_distance",
            "sketch.extend",
            "sketch.break",
            "sketch.scale",
            "sketch.move",
        ],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:PATTERN",
        name: "Pattern",
        label: "PATTERN",
        tip: "Mirror, Circular Pattern & Rectangular Pattern",
        icon: "pattern",
        promoted: &[
            b("sketch.mirror", "Mirror", "mirror"),
            b("sketch.pattern.circular", "Circular", "pattern"),
            b("sketch.pattern.rectangular", "Rectangular", "pattern"),
        ],
        cells: &[],
        commands: &[
            "sketch.mirror",
            "sketch.pattern.circular",
            "sketch.pattern.rectangular",
        ],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:CONSTRAIN",
        name: "Constrain",
        label: "CONSTRAIN",
        tip: "Driving dimensions and geometric constraints",
        icon: "constrain",
        promoted: &[b("sketch.dimension", "Dimension", "dimension")],
        cells: &[
            b("sketch.constraint.horizontal_vertical", "Horiz / Vert", "horizontal_vertical"),
            b("sketch.constraint.coincident", "Coincident", "coincident"),
            b("sketch.constraint.tangent", "Tangent", "tangent"),
            b("sketch.constraint.equal", "Equal", "equal"),
            b("sketch.constraint.parallel", "Parallel", "parallel"),
            b("sketch.constraint.perpendicular", "Perpendicular", "perpendicular"),
        ],
        commands: &[
            "sketch.dimension",
            "sketch.constraint.horizontal_vertical",
            "sketch.constraint.coincident",
            "sketch.constraint.tangent",
            "sketch.constraint.equal",
            "sketch.constraint.parallel",
            "sketch.constraint.perpendicular",
            "sketch.constraint.horizontal",
            "sketch.constraint.vertical",
            "sketch.construction",
            "sketch.constrainer",
            "sketch.constraint.fix",
            "sketch.constraint.midpoint",
            "sketch.constraint.concentric",
            "sketch.constraint.collinear",
            "sketch.constraint.symmetry",
            "sketch.constraint.curvature",
            "sketch.constraint.polygon",
            "sketch.auto_constrain",
            "sketch.auto_constrain_from_datum",
        ],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:REFERENCE",
        name: "Reference",
        label: "REFERENCE",
        tip: "Project, Intersect, Include 3D Geometry & Insert DXF/SVG",
        icon: "project",
        promoted: &[b("sketch.project", "Project", "project")],
        cells: &[],
        commands: &[
            "sketch.project",
            "sketch.intersect",
            "sketch.include_3d",
            "sketch.project_to_surface",
            "sketch.intersection_curve",
            "sketch.spun_profile",
            "sketch.isoparametric_curve",
            "sketch.fit_curves_to_section",
            "sketch.insert_dxf",
            "sketch.insert_svg",
            "canvas.insert",
        ],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:CONFIGURE",
        name: "Configure",
        label: "CONFIGURE",
        tip: "Parameters and Configuration Table",
        icon: "params",
        promoted: &[
            b("parameters.change", "Parameters", "params"),
            b("config.table", "Config Table", "table"),
        ],
        cells: &[],
        commands: &["parameters.change", "config.table", "config.configure"],
        exit: false,
    },
    SectionDef {
        key: "SKETCH:FINISH",
        name: "Finish Sketch",
        label: "FINISH SKETCH",
        tip: "Finish active sketch (Esc)",
        icon: "finish",
        promoted: &[b("sketch.finish", "Finish", "finish")],
        cells: &[],
        commands: &["sketch.finish", "sketch.finish_auto_constrain"],
        exit: true,
    },
];

fn sections_for_tab(tab: &str) -> &'static [SectionDef] {
    match tab {
        "SURFACE" => SURFACE_SECTIONS,
        "ASSEMBLE" => ASSEMBLE_SECTIONS,
        "INSERT" => INSERT_SECTIONS,
        "INSPECT" => INSPECT_SECTIONS,
        "MANAGE" => MANAGE_SECTIONS,
        "VIEW" => VIEW_SECTIONS,
        "SKETCH" => SKETCH_SECTIONS,
        _ => MODEL_SECTIONS,
    }
}

/// Choose a readable icon name in our embed icon set for any command id.
fn icon_for_cmd(id: &str) -> &'static str {
    if id.starts_with("select.filter.") {
        return match id {
            "select.filter.bodies" => "box",
            "select.filter.faces" => "surface",
            "select.filter.edges" => "line",
            "select.filter.vertices" => "point",
            "select.filter.sketches" => "sketch",
            "select.filter.construction" => "plane",
            _ => "select",
        };
    }
    if id.contains("extrude") { "extrude" }
    else if id.contains("revolve") { "revolve" }
    else if id.contains("hole") || id.contains("fastener") || id.contains("thread") { "hole" }
    else if id.contains("sweep") || id.contains("pipe") || id.contains("coil") { "sweep" }
    else if id.contains("loft") || id.contains("boundary") || id.contains("patch") { "loft" }
    else if id.contains("box") || id.contains("bounding") { "box" }
    else if id.contains("cylinder") || id.contains("cone") { "cylinder" }
    else if id.contains("sphere") || id.contains("torus") { "sphere" }
    else if id.contains("fillet") { "fillet" }
    else if id.contains("chamfer") || id.contains("draft") { "chamfer" }
    else if id.contains("shell") || id.contains("thicken") { "shell" }
    else if id.contains("combine") || id.contains("stitch") || id.contains("contact") { "combine" }
    else if id.contains("move") || id.contains("align") || id.contains("scale") { "move" }
    else if id.contains("mirror") { "mirror" }
    else if id.contains("pattern") { "pattern" }
    else if id.contains("plane") { "plane" }
    else if id.contains("axis") { "axis" }
    else if id.contains("point") { "point" }
    else if id.contains("trim") || id.contains("break") || id.contains("split") { "trim" }
    else if id.contains("offset") { "offset" }
    else if id.contains("extend") { "extend" }
    else if id.contains("surface") || id.contains("midsurface") { "surface" }
    else if id.contains("mesh") { "mesh" }
    else if id.contains("component") || id.contains("rigid_group") { "component" }
    else if id.contains("joint") || id.contains("assembly.constraint") { "joint" }
    else if id.contains("ground") || id.contains("position") || id.contains("center_of_mass") { "origin" }
    else if id.contains("motion") || id.contains("explode") { "motion" }
    else if id.contains("insert") || id.contains("import") { "import" }
    else if id.contains("export") || id.contains("save_mesh") { "export" }
    else if id.contains("canvas") { "image" }
    else if id.contains("library") || id.contains("parts.") || id.contains("gear") || id.contains("pulley") { "library" }
    else if id.contains("link") { "link" }
    else if id.contains("section") { "section" }
    else if id.contains("measure") || id.contains("interference") || id.contains("compare") { "measure" }
    else if id.contains("zebra") || id.contains("curvature") || id.contains("isocurve") || id.contains("continuity") { "zebra" }
    else if id.contains("parameters") { "params" }
    else if id.contains("config") || id.contains("properties") || id.contains("inspect") { "table" }
    else if id.contains("appearance") { "appearance" }
    else if id.contains("material") { "material" }
    else if id.contains("view.") { "view" }
    else if id.contains("rectangle") || id.contains("rect") || id.contains("polygon") || id.contains("slot") { "rect" }
    else if id.contains("circle") || id.contains("ellipse") { "circle" }
    else if id.contains("arc") || id.contains("spline") || id.contains("conic") { "arc" }
    else if id.contains("line") { "line" }
    else if id.contains("dimension") { "dimension" }
    else if id.contains("constraint") || id.contains("constrain") { "constrain" }
    else if id.contains("project") || id.contains("intersect") || id.contains("include") { "project" }
    else if id.contains("finish") { "finish" }
    else if id.contains("sketch") { "sketch" }
    else if id.contains("undo") { "undo" }
    else if id.contains("redo") { "redo" }
    else { "placeholder" }
}

/// Human-readable label for a command id, preferring `host.command(id)` when registered.
fn label_for_cmd(host: &SolidCraftHost, id: &str) -> String {
    match id {
        "select.filter.bodies" => return "Select Bodies".into(),
        "select.filter.faces" => return "Select Faces".into(),
        "select.filter.edges" => return "Select Edges".into(),
        "select.filter.vertices" => return "Select Vertices".into(),
        "select.filter.sketches" => return "Select Sketches".into(),
        "select.filter.construction" => return "Select Construction".into(),
        "material.assign" => return "Physical Material (OMP)".into(),
        "appearance.assign" => return "Appearance (OMP)".into(),
        "material.properties.validate" => return "Validate Material Properties".into(),
        "library.inspect" => return "Inspect OMP Material Library".into(),
        "library.export" => return "Export OMP Materials…".into(),
        "library.apply" => return "Apply Material to Assembly".into(),
        _ => {}
    }
    if let Some(c) = host.command(id) {
        if !c.label.is_empty() {
            return c.label.to_string();
        }
    }
    // Derive readable Title Case from dotted id, e.g. "construct.plane.offset" -> "Plane Offset"
    let tail = id
        .split_once('.')
        .map(|(_, rest)| rest)
        .unwrap_or(id);
    tail.split(['.', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), ch.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Build `solidcraft_ui_kit::Item` menu entries for all commands in a ribbon section.
fn build_section_items(
    host: &SolidCraftHost,
    state: &SolidCraftRibbonState,
    sec: &SectionDef,
) -> Vec<Item> {
    sec.commands
        .iter()
        .map(|&cmd_id| {
            let label = label_for_cmd(host, cmd_id);
            let icon = icon_for_cmd(cmd_id);
            let mut item = Item::action(cmd_id, &label, icon);
            if cmd_id.starts_with("select.filter.") {
                item = item.checked(state.select_filters.is_on(cmd_id)).keep_open(true);
            } else if let Some(c) = host.command(cmd_id) {
                if let Some(k) = c.shortcut {
                    item = item.key(k);
                }
            }
            item
        })
        .collect()
}

/// Draw the top ribbon (tab strip + responsive collapsible command groups +
/// expandable section dropdown menus).
pub fn draw_top_ribbon(
    ui: &mut egui::Ui,
    host: &SolidCraftHost,
    state: &mut SolidCraftRibbonState,
) -> Vec<SolidCraftAction> {
    draw_top_ribbon_with_lead(ui, host, state, 0.0, |_| {})
}

/// Like [`draw_top_ribbon`], with `lead_w` points at the left end of the tab row handed to
/// `lead`. Kept for API compatibility; OMP's Geometry Editor calls [`draw_top_ribbon`] directly.
pub fn draw_top_ribbon_with_lead(
    ui: &mut egui::Ui,
    host: &SolidCraftHost,
    state: &mut SolidCraftRibbonState,
    lead_w: f32,
    lead: impl FnOnce(&mut egui::Ui),
) -> Vec<SolidCraftAction> {
    install_embed_look();
    let t = Tokens::get();
    let mut actions = Vec::new();
    let in_sketch = host.active_sketch().is_some();

    // Auto-enter contextual SKETCH tab when sketch mode starts.
    if in_sketch && state.active_tab != "SKETCH" {
        state.return_tab = state.active_tab.clone();
        state.active_tab = "SKETCH".to_string();
        state.open_section = None;
    }

    let ribbon_h = TAB_ROW_HEIGHT + if state.show_labels { GROUP_HEIGHT } else { ribbon::ICON_GROUP_HEIGHT } + 2.0;
    let avail_w = ui.available_width().max(320.0);
    let (full_rect, _) = ui.allocate_exact_size(vec2(avail_w, ribbon_h), Sense::hover());

    // Ribbon backdrop matching SolidCraft surface tokens.
    ui.painter().rect_filled(full_rect, 0.0, t.panel);
    ui.painter().line_segment(
        [pos2(full_rect.left(), full_rect.bottom()), pos2(full_rect.right(), full_rect.bottom())],
        egui::Stroke::new(1.0, t.border),
    );

    let lead_w = lead_w.clamp(0.0, (full_rect.width() - 160.0).max(0.0));
    if lead_w > 0.0 {
        let lead_rect = Rect::from_min_size(full_rect.min, vec2(lead_w, TAB_ROW_HEIGHT));
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(lead_rect).layout(egui::Layout::left_to_right(egui::Align::Center)),
            lead,
        );
    }
    let tab_rect = Rect::from_min_size(
        pos2(full_rect.left() + lead_w, full_rect.top()),
        vec2(full_rect.width() - lead_w, TAB_ROW_HEIGHT),
    );
    let row_rect = Rect::from_min_max(pos2(full_rect.left(), tab_rect.bottom() + 1.0), full_rect.max);

    let tab_defs: &[(&str, &str, bool)] = &[
        ("MODEL", "Model", false),
        ("SURFACE", "Surface", false),
        ("ASSEMBLE", "Assemble", false),
        ("INSERT", "Insert", false),
        ("INSPECT", "Inspect", false),
        ("MANAGE", "Manage", false),
        ("VIEW", "View", false),
        ("SKETCH", "Sketch", true),
    ];

    let tabs_vec: Vec<Tab<'_>> = tab_defs
        .iter()
        .map(|&(id, label, contextual)| Tab {
            id,
            label,
            accent: tab_accent(&t, id),
            contextual,
            aliases: &[],
        })
        .collect();

    let no_menu = |_: Rect| false;
    let active_accent = tab_accent(&t, &state.active_tab);
    let tabs_out = ribbon::tabs(
        ui,
        &Tabs {
            tabs: tabs_vec,
            active: &state.active_tab,
            add: None,
            menu_open_from: &no_menu,
            search_width: 0.0,
            buttons: Vec::new(),
            floating: false,
            underline: Some(active_accent.color),
            handles: TabHandles {
                tab: "omp_sc_tab",
                tab_rect: "omp_sc_tab_rect",
                add: "omp_sc_tab_add",
                action: "omp_sc_tab_action",
            },
        },
        tab_rect,
    );

    for act in tabs_out.actions {
        if let TabAction::Select { index, .. } = act {
            if let Some(&(id, _, _)) = tab_defs.get(index) {
                if state.active_tab != id {
                    state.active_tab = id.to_string();
                    state.open_section = None;
                    actions.push(SolidCraftAction::SelectTab(id.to_string()));
                }
            }
        }
    }

    // Build SolidCraft ribbon groups for the active tab.
    let painter = ui.painter().clone();
    let active_tool = state.active_tool.as_deref();
    let sections = sections_for_tab(&state.active_tab);
    let has_exit = sections.last().is_some_and(|s| s.exit);
    let open_sec_key = state.open_section.as_deref();

    let mk_btn = |def: &BtnDef, exit: bool| -> Button<'static> {
        let w = if state.show_labels { ribbon::button_width(&painter, def.label) } else { 38.0 };
        let pressed = if def.id.starts_with("select.filter.") {
            state.select_filters.is_on(def.id)
        } else {
            !exit && active_tool == Some(def.id)
        };
        Button {
            id: def.id,
            run: def.id,
            label: def.label,
            name: def.label,
            icon: def.icon,
            size: ButtonSize {
                width: w,
                min_width: if state.show_labels { BUTTON_MIN_WIDTH } else { 34.0 },
            },
            enabled: true,
            planned: false,
            pressed,
            exit,
            split: None,
            app_paints: false,
            covers: &[],
        }
    };

    let groups: Vec<Group<'_>> = sections
        .iter()
        .map(|sec| {
            let buttons: Vec<Button<'static>> = sec.promoted.iter().map(|d| mk_btn(d, sec.exit)).collect();
            let cells: Vec<Button<'static>> = sec.cells.iter().map(|d| mk_btn(d, false)).collect();
            let more = build_section_items(host, state, sec);
            Group {
                key: sec.key,
                name: sec.name,
                label: sec.label,
                tip: sec.tip,
                buttons,
                cells,
                commands: sec.commands.to_vec(),
                icon: Some(sec.icon),
                enabled: !sec.commands.is_empty(),
                open: open_sec_key == Some(sec.key),
                running: active_tool,
                more,
            }
        })
        .collect();

    let mut no_more = |_: usize| None;
    let out = ribbon::show(
        ui,
        &Row {
            groups,
            labels: state.show_labels,
            small_icons: false,
            accent: active_accent,
            exit: has_exit,
            reveal: None,
            more_tip: "More tools",
            handles: Handles {
                button: &["omp_sc_btn"],
                button_rect: "omp_sc_btn_rect",
                split: "omp_sc_split",
                cell: &["omp_sc_cell"],
                collapsed: "omp_sc_col",
                section: "omp_sc_sec",
                section_target: "omp_sc_sec_t",
                group: "omp_sc_grp",
                running: "omp_sc_run",
                reveal: "omp_sc_rev",
                more: "omp_sc_more",
                more_row: "omp_sc_more_row",
                collapsed_count: "omp_sc_col_n",
                more_count: "omp_sc_more_n",
                trimmed_count: "omp_sc_trim",
                drag: "omp_sc_drag",
                drag_remove: "omp_sc_drag_rm",
            },
        },
        row_rect,
        &mut no_more,
    );

    // Handle ribbon button clicks and section dropdown toggles.
    let mut toggled_section: Option<usize> = None;
    for act in out.actions {
        match act {
            ribbon::Action::Run { id, .. } => {
                state.open_section = None;
                actions.push(SolidCraftAction::Command(id));
            }
            ribbon::Action::Section { group } | ribbon::Action::Open { group } => {
                toggled_section = Some(group);
            }
            ribbon::Action::Menu { .. } | ribbon::Action::Drop { .. } => {}
        }
    }
    for picked in out.menu_picked {
        actions.push(SolidCraftAction::Command(picked.id));
    }

    if let Some(gi) = toggled_section {
        if let Some(sec) = sections.get(gi) {
            if state.open_section.as_deref() == Some(sec.key) {
                state.open_section = None;
                state.section_just_opened = false;
            } else {
                state.open_section = Some(sec.key.to_string());
                state.section_just_opened = true;
            }
        }
    }

    // Render the active expandable section dropdown menu via `solidcraft_ui_kit::Menu::popup`.
    if let Some(open_key) = state.open_section.clone() {
        let found = sections
            .iter()
            .enumerate()
            .find(|(_, s)| s.key == open_key)
            .and_then(|(gi, sec)| {
                out.groups
                    .iter()
                    .find(|g| g.group == gi)
                    .map(|g| (sec, g.label))
            });
        if let Some((sec, anchor_rect)) = found {
            let items = build_section_items(host, state, sec);
            let menu_id = egui::Id::unique(("omp_sc_sec_popup", sec.key));
            let just_opened = std::mem::take(&mut state.section_just_opened);
            let mout = Menu::popup(ui.ctx(), menu_id, MenuAnchor::Rect(anchor_rect), &items, just_opened);
            if let Some(picked) = mout.picked {
                let keep = picked.keep_open;
                actions.push(SolidCraftAction::Command(picked.id));
                if !keep {
                    state.open_section = None;
                }
            } else if mout.close {
                state.open_section = None;
            }
        } else {
            state.open_section = None;
        }
    }

    actions
}

/// Process CAD keyboard shortcuts when no text input owns keyboard focus.
pub fn handle_shortcuts(
    ctx: &egui::Context,
    host: &SolidCraftHost,
    state: &mut SolidCraftRibbonState,
) -> Vec<SolidCraftAction> {
    let mut actions = Vec::new();
    if ctx.egui_wants_keyboard_input() {
        // Still allow Escape to close command palette even while typing in its search box.
        if state.palette_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
            state.palette_open = false;
        }
        return actions;
    }

    let in_sketch = host.active_sketch().is_some() || state.active_tab == "SKETCH";

    ctx.input(|i| {
        let cmd_mod = i.modifiers.command || i.modifiers.ctrl;
        let shift = i.modifiers.shift;
        let alt = i.modifiers.alt;

        // Command palette: Shift+K
        if !cmd_mod && !alt && shift && i.key_pressed(Key::K) {
            state.palette_open = !state.palette_open;
            state.last_shortcut = Some("Shift+K → Command Palette".into());
            actions.push(SolidCraftAction::TogglePalette);
            return;
        }

        // Undo / Redo
        if cmd_mod && !alt && !shift && i.key_pressed(Key::Z) {
            state.last_shortcut = Some("Ctrl+Z → Undo".into());
            actions.push(SolidCraftAction::Command("edit.undo".into()));
            return;
        }
        if cmd_mod && !alt && ((shift && i.key_pressed(Key::Z)) || (!shift && i.key_pressed(Key::Y))) {
            state.last_shortcut = Some("Ctrl+Y → Redo".into());
            actions.push(SolidCraftAction::Command("edit.redo".into()));
            return;
        }

        if cmd_mod || alt {
            return;
        }

        // Escape: close section menu, palette, cancel tool, or finish sketch
        if i.key_pressed(Key::Escape) {
            if state.open_section.is_some() {
                state.open_section = None;
            } else if state.palette_open {
                state.palette_open = false;
            } else if state.active_tool.is_some() {
                state.active_tool = None;
                state.last_shortcut = Some("Esc → Cancel Tool".into());
            } else if host.active_sketch().is_some() {
                state.last_shortcut = Some("Esc → Finish Sketch".into());
                actions.push(SolidCraftAction::Command("sketch.finish".into()));
            }
            return;
        }

        // View shortcuts (F6 = Home Iso, 1-7 standard CAD orthographic/iso views)
        if i.key_pressed(Key::F6) {
            state.last_shortcut = Some("F6 → Home Iso".into());
            actions.push(SolidCraftAction::View(ViewShortcut::HomeIso));
            return;
        }
        if !shift {
            let view_key = [
                (Key::Num1, ViewShortcut::Front, "1 → Front View"),
                (Key::Num2, ViewShortcut::Back, "2 → Back View"),
                (Key::Num3, ViewShortcut::Right, "3 → Right View"),
                (Key::Num4, ViewShortcut::Left, "4 → Left View"),
                (Key::Num5, ViewShortcut::Top, "5 → Top View"),
                (Key::Num6, ViewShortcut::Bottom, "6 → Bottom View"),
                (Key::Num7, ViewShortcut::HomeIso, "7 → Iso View"),
            ];
            for (k, vs, label) in view_key {
                if i.key_pressed(k) {
                    state.last_shortcut = Some(label.into());
                    actions.push(SolidCraftAction::View(vs));
                    return;
                }
            }
        }

        if shift {
            return;
        }

        // Single-key SolidCraft CAD shortcuts
        if i.key_pressed(Key::S) {
            state.last_shortcut = Some("S → Create Sketch".into());
            actions.push(SolidCraftAction::Command("sketch.create".into()));
        } else if in_sketch && i.key_pressed(Key::L) {
            state.last_shortcut = Some("L → Sketch Line".into());
            actions.push(SolidCraftAction::Command("sketch.line".into()));
        } else if in_sketch && i.key_pressed(Key::R) {
            state.last_shortcut = Some("R → Sketch Rectangle".into());
            actions.push(SolidCraftAction::Command("sketch.rectangle.two_point".into()));
        } else if in_sketch && i.key_pressed(Key::C) {
            state.last_shortcut = Some("C → Sketch Circle".into());
            actions.push(SolidCraftAction::Command("sketch.circle.center".into()));
        } else if i.key_pressed(Key::D) {
            state.last_shortcut = Some("D → Dimension".into());
            actions.push(SolidCraftAction::Command("sketch.dimension".into()));
        } else if i.key_pressed(Key::E) {
            state.last_shortcut = Some("E → Extrude".into());
            actions.push(SolidCraftAction::Command("solid.extrude".into()));
        } else if i.key_pressed(Key::V) {
            state.last_shortcut = Some("V → Revolve".into());
            actions.push(SolidCraftAction::Command("solid.revolve".into()));
        } else if i.key_pressed(Key::F) {
            state.last_shortcut = Some("F → Fillet".into());
            actions.push(SolidCraftAction::Command("solid.fillet".into()));
        } else if i.key_pressed(Key::H) {
            state.last_shortcut = Some("H → Hole".into());
            actions.push(SolidCraftAction::Command("solid.hole".into()));
        } else if i.key_pressed(Key::J) {
            state.last_shortcut = Some("J → Joint".into());
            actions.push(SolidCraftAction::Command("joint.create".into()));
        } else if i.key_pressed(Key::M) {
            state.last_shortcut = Some("M → OMP Material".into());
            actions.push(SolidCraftAction::Command("material.assign".into()));
        } else if i.key_pressed(Key::P) {
            state.last_shortcut = Some("P → Parameters".into());
            actions.push(SolidCraftAction::Command("parameters.change".into()));
        } else if i.key_pressed(Key::I) {
            state.last_shortcut = Some("I → Measure".into());
            actions.push(SolidCraftAction::Command("inspect.measure".into()));
        } else if i.key_pressed(Key::Delete) && state.selected_feature.is_some() {
            // Only an explicitly selected timeline step is deleted (never "the last one").
            state.last_shortcut = Some("Del → Delete selected feature".into());
            actions.push(SolidCraftAction::Command("timeline.delete".into()));
        }
    });

    actions
}

/// Draw the bottom feature timeline bar using `solidcraft_ui_kit::history_bar::strip`.
pub fn draw_timeline_bar(
    ui: &mut egui::Ui,
    host: &SolidCraftHost,
    state: &mut SolidCraftRibbonState,
) -> Vec<SolidCraftAction> {
    install_embed_look();
    let t = Tokens::get();
    let mut actions = Vec::new();
    let feats = host.features();
    let n = feats.len();
    let marker = host.session.doc.marker.unwrap_or(n);
    let accent = tab_accent(&t, &state.active_tab);
    let selected_feature = state.selected_feature;

    ui.horizontal(|ui| {
        if ui.add_enabled(marker > 0, egui::Button::new("|<").small()).on_hover_text("Roll to start").clicked() {
            actions.push(SolidCraftAction::TimelineRoll(Some(0)));
        }
        if ui.add_enabled(marker > 0, egui::Button::new("<").small()).on_hover_text("Step back").clicked() {
            actions.push(SolidCraftAction::TimelineStepBack);
        }
        if ui.add_enabled(marker < n, egui::Button::new(">").small()).on_hover_text("Step forward").clicked() {
            actions.push(SolidCraftAction::TimelineStepForward);
        }
        if ui.add_enabled(marker < n, egui::Button::new(">|").small()).on_hover_text("Roll to end").clicked() {
            actions.push(SolidCraftAction::TimelineRoll(None));
        }

        let strip_h = 30.0;
        let avail_w = ui.available_width().max(180.0);
        let (rect, _) = ui.allocate_exact_size(vec2(avail_w, strip_h), Sense::hover());

        struct TimelineContents<'a> {
            feats: &'a [crate::host::FeatureSummary],
            marker: usize,
            selected: Option<u64>,
        }
        impl HistoryContents for TimelineContents<'_> {
            fn entries(&mut self, strip: &mut HistoryStrip<'_, '_>) {
                for (slot, f) in self.feats.iter().enumerate() {
                    let icon = if f.kind.contains("Sketch") {
                        "sketch"
                    } else if f.kind.contains("Extrude") {
                        "extrude"
                    } else if f.kind.contains("Revolve") {
                        "revolve"
                    } else if f.kind.contains("Fillet") {
                        "fillet"
                    } else if f.kind.contains("Chamfer") {
                        "chamfer"
                    } else if f.kind.contains("Shell") {
                        "shell"
                    } else if f.kind.contains("Cylinder") {
                        "cylinder"
                    } else if f.kind.contains("Sphere") {
                        "sphere"
                    } else if f.kind.contains("Hole") {
                        "hole"
                    } else if f.kind.contains("Sweep") {
                        "sweep"
                    } else if f.kind.contains("Loft") {
                        "loft"
                    } else if f.kind.contains("Combine") {
                        "combine"
                    } else if f.kind.contains("Plane") {
                        "plane"
                    } else if f.kind.contains("Axis") {
                        "axis"
                    } else if f.kind.contains("Point") {
                        "point"
                    } else if f.kind.contains("Surface") {
                        "surface"
                    } else {
                        "box"
                    };
                    let tip = || StatusTip {
                        head: format!("{} ({})", f.name, f.kind),
                        error: f.has_error.then(|| "Feature failed to evaluate".to_string()),
                        warning: f.suppressed.then(|| "Suppressed".to_string()),
                        tail: "Click to select · double-click to edit · right-click for suppress / delete".to_string(),
                    };
                    strip.step(&HistoryStep {
                        id: f.id,
                        slot,
                        label: &f.name,
                        icon,
                        icon_accent: None,
                        state: StepState {
                            selected: self.selected == Some(f.id),
                            highlighted: false,
                            rolled_back: f.rolled_back,
                            suppressed: f.suppressed,
                            last_done: self.marker > 0 && slot + 1 == self.marker,
                        },
                        error: f.has_error,
                        warning: false,
                        ink: None,
                        tip: &tip,
                        handle: None,
                    });
                }
            }
        }

        let bar = HistoryBar {
            marker_tip: "Drag to roll parametric timeline",
            accent,
            drag_accent: accent,
            marker,
            steps: n,
            floating: false,
            reorder: true,
            handles: history_bar::Handles {
                marker: "omp_sc_hist_marker",
                step: "omp_sc_hist_step",
            },
        };
        let mut contents = TimelineContents { feats: &feats, marker, selected: selected_feature };
        let out = history_bar::strip(ui, &bar, rect, rect, "omp_sc_timeline_scroll", &mut contents);

        for act in out.actions {
            match act {
                history_bar::Action::Seek { slot, .. } => {
                    actions.push(SolidCraftAction::TimelineRoll(if slot >= n { None } else { Some(slot) }));
                }
                history_bar::Action::Select { step, .. } => {
                    state.selected_feature = Some(step);
                    actions.push(SolidCraftAction::FeatureSelect(step));
                }
                history_bar::Action::Edit(step) => {
                    state.selected_feature = Some(step);
                    actions.push(SolidCraftAction::FeatureEdit(step));
                }
                history_bar::Action::Menu { step, at } => {
                    state.selected_feature = Some(step);
                    state.timeline_menu = Some((step, at));
                }
                history_bar::Action::Reorder { step, slot, .. } => {
                    actions.push(SolidCraftAction::FeatureReorder { id: step, slot });
                }
            }
        }
    });

    actions
}

/// Draw the searchable SolidCraft command palette modal (`Shift+K`).
pub fn draw_command_palette(
    ctx: &egui::Context,
    host: &SolidCraftHost,
    state: &mut SolidCraftRibbonState,
) -> Option<String> {
    if !state.palette_open {
        return None;
    }
    let mut chosen = None;
    let mut open = state.palette_open;
    egui::Window::new("CAD Command Palette (Shift+K)")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(460.0)
        .anchor(egui::Align2::CENTER_TOP, vec2(0.0, 72.0))
        .show(ctx, |ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut state.palette_query)
                    .hint_text("Search CAD commands (e.g. extrude, fillet, step, joint, material)...")
                    .desired_width(f32::INFINITY),
            );
            resp.request_focus();
            ui.separator();

            let q = state.palette_query.trim().to_ascii_lowercase();
            let omp_cmds: &[(&str, &str, Option<&str>)] = &[
                ("omp.convert_to_model", "OMP: Convert Assembly to Multiphysics Model", None),
                ("material.assign", "OMP: Assign Physical Material", Some("M")),
                ("appearance.assign", "OMP: Edit Material Appearance", None),
                ("material.properties.validate", "OMP: Validate Material Properties", None),
                ("omp.expose_casesetup", "OMP: Expose Parameters to CaseSetup", None),
                ("omp.migrate_mates", "OMP: Migrate Assembly Mates to Chrono Joints", None),
                ("omp.prep_defeature", "OMP: Defeature Small Holes & Fillets", None),
                ("omp.prep_midsurface", "OMP: Extract Shell Midsurface", None),
                ("omp.prep_beam", "OMP: Extract Beam Centerline", None),
                ("omp.prep_fluid", "OMP: Extract Internal/External Fluid Volume", None),
                ("omp.push_asset", "OMP: Push Solid to Project Geometry Asset", None),
            ];

            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for &(id, label, key) in omp_cmds {
                    if !q.is_empty() && !id.to_ascii_lowercase().contains(&q) && !label.to_ascii_lowercase().contains(&q) {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        if ui.button(label).clicked() {
                            chosen = Some(id.to_string());
                        }
                        if let Some(k) = key {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.weak(k);
                            });
                        }
                    });
                }
                ui.separator();
                for cmd in host.commands().into_iter().take(200) {
                    if !q.is_empty()
                        && !cmd.id.to_ascii_lowercase().contains(&q)
                        && !cmd.label.to_ascii_lowercase().contains(&q)
                    {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        let text = format!("{}  ({})", cmd.label, cmd.id);
                        if ui.add_enabled(cmd.enabled, egui::Button::new(text)).clicked() {
                            chosen = Some(cmd.id.to_string());
                        }
                        if let Some(k) = cmd.shortcut {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.weak(k);
                            });
                        }
                    });
                }
            });
        });

    if chosen.is_some() {
        state.palette_open = false;
        state.palette_query.clear();
    } else {
        state.palette_open = open;
    }
    chosen
}

/// Format a modifier + key chord for display in shortcut reference sheets.
pub fn format_shortcut_hint(mods: Modifiers, key: Key) -> String {
    let mut parts = Vec::new();
    if mods.ctrl || mods.command {
        parts.push("Ctrl");
    }
    if mods.shift {
        parts.push("Shift");
    }
    if mods.alt {
        parts.push("Alt");
    }
    let k = format!("{key:?}");
    parts.push(&k);
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_actions_compare_by_step_and_slot() {
        assert_eq!(SolidCraftAction::FeatureSelect(4), SolidCraftAction::FeatureSelect(4));
        assert_ne!(SolidCraftAction::FeatureSelect(4), SolidCraftAction::FeatureEdit(4));
        assert_eq!(SolidCraftAction::FeatureReorder { id: 7, slot: 2 }, SolidCraftAction::FeatureReorder { id: 7, slot: 2 });
        assert_ne!(SolidCraftAction::FeatureReorder { id: 7, slot: 2 }, SolidCraftAction::FeatureReorder { id: 7, slot: 3 });
    }

    #[test]
    fn ribbon_state_starts_without_a_selected_step() {
        let s = SolidCraftRibbonState::default();
        assert_eq!(s.active_tab, "MODEL");
        assert!(s.selected_feature.is_none() && s.timeline_menu.is_none());
        assert!(!s.palette_open && s.palette_query.is_empty());
        assert!(s.open_section.is_none());
    }

    #[test]
    fn selection_filters_toggle_each_kind() {
        let mut f = SelectionFilters::default();
        assert!(f.bodies && f.faces && f.edges && !f.vertices && f.sketches && f.construction);
        assert_eq!(f.toggle("select.filter.vertices"), Some(("Vertices", true)));
        assert!(f.vertices);
        assert_eq!(f.toggle("select.filter.bodies"), Some(("Bodies", false)));
        assert!(!f.bodies);
        assert_eq!(f.toggle("other"), None);
    }

    #[test]
    fn all_tabs_have_sections_and_commands() {
        for tab in ["MODEL", "SURFACE", "ASSEMBLE", "INSERT", "INSPECT", "MANAGE", "VIEW", "SKETCH"] {
            let secs = sections_for_tab(tab);
            assert!(!secs.is_empty(), "tab {tab} has sections");
            for s in secs {
                assert!(!s.commands.is_empty(), "section {} has commands", s.key);
            }
        }
    }
}
