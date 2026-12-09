//! Original geometric SVG icons and code-drawn glyphs installed into `solidcraft-ui-kit`.
//!
//! Replaces brand artwork so the embedded SolidCraft ribbon, timeline, and browser render crisp,
//! theme-aware icons under the workspace license.

use std::sync::Once;

use egui::{Color32, Painter, Pos2, Rect, Stroke, pos2, vec2};
use solidcraft_theme::Tokens;
use solidcraft_ui_kit::icons::{
    IconData, IconSet,
    glyphs::{self, Glyphs},
};
use solidcraft_ui_kit::window_chrome::Caption;

// Color role source hex constants understood by `solidcraft-ui-kit::icons`:
//   #111111 -> ink / line (primary stroke)
//   #3b82f6 -> active-1 (primary accent fill/stroke)
//   #93c5fd -> active-2 (soft accent fill)
//   #94a3b8 -> passive-1 (muted geometry stroke)
//   #cbd5e1 -> passive-2 (muted geometry fill)

const ROLE_NAMES: &[&str] = &["ink", "line", "guide", "active-1", "active-2", "passive-1", "passive-2"];
const ROLE_HEX: &[&str] = &["#111111", "#222222", "#64748b", "#3b82f6", "#93c5fd", "#94a3b8", "#cbd5e1"];

const LIGHT_PALETTE: &[[u8; 3]] = &[
    [30, 35, 44],
    [45, 52, 64],
    [100, 116, 139],
    [37, 99, 235],
    [147, 197, 253],
    [100, 116, 139],
    [203, 213, 225],
];

const DARK_PALETTE: &[[u8; 3]] = &[
    [226, 232, 240],
    [203, 213, 225],
    [148, 163, 184],
    [96, 165, 250],
    [59, 130, 246],
    [148, 163, 184],
    [71, 85, 105],
];

const MASTERS: &[(&str, &str, &str)] = &[
    (
        "placeholder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 20 L 32 10 L 50 20 L 50 44 L 32 54 L 14 44 Z" fill="#cbd5e1" stroke="#111111" stroke-width="3"/><path d="M 14 20 L 32 30 L 50 20 M 32 30 L 32 54" fill="none" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "sketch",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 14 L 50 14 L 50 50 L 10 50 Z" fill="none" stroke="#3b82f6" stroke-width="3.5"/><path d="M 18 42 L 42 18 L 48 24 L 24 48 L 16 50 Z" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "line",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 50 L 52 14" fill="none" stroke="#111111" stroke-width="4"/><circle cx="12" cy="50" r="5" fill="#3b82f6"/><circle cx="52" cy="14" r="5" fill="#3b82f6"/></svg>"##,
    ),
    (
        "rect",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 52 16 L 52 48 L 12 48 Z" fill="#93c5fd" stroke="#111111" stroke-width="3.5"/><circle cx="12" cy="16" r="4" fill="#3b82f6"/><circle cx="52" cy="48" r="4" fill="#3b82f6"/></svg>"##,
    ),
    (
        "circle",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="#93c5fd" stroke="#111111" stroke-width="3.5"/><circle cx="32" cy="32" r="4" fill="#3b82f6"/></svg>"##,
    ),
    (
        "arc",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 A 34 34 0 0 1 50 14" fill="none" stroke="#111111" stroke-width="4"/><circle cx="14" cy="48" r="4.5" fill="#3b82f6"/><circle cx="50" cy="14" r="4.5" fill="#3b82f6"/></svg>"##,
    ),
    (
        "dimension",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 12 48 M 52 16 L 52 48 M 12 32 L 52 32" fill="none" stroke="#3b82f6" stroke-width="3.5"/><path d="M 20 26 L 12 32 L 20 38 M 44 26 L 52 32 L 44 38" fill="none" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "constrain",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 46 L 50 46 M 18 16 L 18 46" fill="none" stroke="#111111" stroke-width="3.5"/><path d="M 18 34 L 30 34 L 30 46" fill="none" stroke="#3b82f6" stroke-width="3"/></svg>"##,
    ),
    (
        "finish",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="22" fill="#3b82f6"/><path d="M 20 33 L 28 41 L 45 23" fill="none" stroke="#111111" stroke-width="4.5"/></svg>"##,
    ),
    (
        "extrude",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 44 L 32 54 L 50 44 L 32 34 Z" fill="#cbd5e1" stroke="#111111" stroke-width="2.5"/><path d="M 14 22 L 32 32 L 50 22 L 32 12 Z" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/><path d="M 14 22 L 14 44 M 50 22 L 50 44 M 32 32 L 32 54" fill="none" stroke="#111111" stroke-width="2.5"/><path d="M 32 22 L 32 6 M 26 12 L 32 6 L 38 12" fill="none" stroke="#3b82f6" stroke-width="3.5"/></svg>"##,
    ),
    (
        "revolve",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 8 L 32 56" fill="none" stroke="#3b82f6" stroke-width="3"/><path d="M 16 20 L 48 20 L 44 46 L 20 46 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "box",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 20 L 32 10 L 52 20 L 52 44 L 32 54 L 12 44 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 12 20 L 32 30 L 52 20 M 32 30 L 32 54" fill="none" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "cylinder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 18 L 16 46 A 16 8 0 0 0 48 46 L 48 18 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 16 18 A 16 8 0 0 1 48 18 A 16 8 0 0 1 16 18 Z" fill="#cbd5e1" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "sphere",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="21" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 11 32 A 21 8 0 0 0 53 32" fill="none" stroke="#3b82f6" stroke-width="2.5"/></svg>"##,
    ),
    (
        "hole",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 18 L 52 18 L 52 50 L 12 50 Z" fill="#cbd5e1" stroke="#111111" stroke-width="3"/><circle cx="32" cy="34" r="10" fill="#3b82f6" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "fillet",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 50 L 14 26 Q 14 14 26 14 L 50 14" fill="none" stroke="#3b82f6" stroke-width="5"/><path d="M 14 26 L 14 14 L 26 14" fill="none" stroke="#94a3b8" stroke-width="2.5"/></svg>"##,
    ),
    (
        "chamfer",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 50 L 14 28 L 28 14 L 50 14" fill="none" stroke="#3b82f6" stroke-width="5"/><path d="M 14 28 L 14 14 L 28 14" fill="none" stroke="#94a3b8" stroke-width="2.5"/></svg>"##,
    ),
    (
        "shell",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 52 16 L 52 50 L 12 50 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 20 24 L 44 24 L 44 42 L 20 42 Z" fill="#cbd5e1" stroke="#3b82f6" stroke-width="3"/></svg>"##,
    ),
    (
        "combine",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 38 16 L 38 42 L 12 42 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 26 24 L 52 24 L 52 50 L 26 50 Z" fill="#3b82f6" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "component",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 22 L 28 14 L 44 22 L 44 40 L 28 48 L 12 40 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 30 30 L 44 22 L 54 28 L 54 44 L 40 52 L 30 46 Z" fill="#3b82f6" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "joint",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="22" cy="32" r="12" fill="none" stroke="#111111" stroke-width="3.5"/><circle cx="42" cy="32" r="12" fill="none" stroke="#3b82f6" stroke-width="3.5"/><circle cx="32" cy="32" r="4" fill="#3b82f6"/></svg>"##,
    ),
    (
        "material",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="#cbd5e1" stroke="#111111" stroke-width="3"/><path d="M 32 12 A 20 20 0 0 1 52 32 L 32 32 Z" fill="#3b82f6"/></svg>"##,
    ),
    (
        "params",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 18 L 48 18 M 16 32 L 48 32 M 16 46 L 48 46" fill="none" stroke="#111111" stroke-width="3.5"/><circle cx="26" cy="18" r="5" fill="#3b82f6"/><circle cx="40" cy="32" r="5" fill="#3b82f6"/><circle cx="22" cy="46" r="5" fill="#3b82f6"/></svg>"##,
    ),
    (
        "measure",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 38 L 44 12 L 54 24 L 20 50 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 22 29 L 27 35 M 31 22 L 36 28 M 40 15 L 45 21" fill="none" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "import",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 40 L 14 52 L 50 52 L 50 40" fill="none" stroke="#111111" stroke-width="3.5"/><path d="M 32 12 L 32 42 M 22 32 L 32 42 L 42 32" fill="none" stroke="#3b82f6" stroke-width="4"/></svg>"##,
    ),
    (
        "export",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 40 L 14 52 L 50 52 L 50 40" fill="none" stroke="#111111" stroke-width="3.5"/><path d="M 32 42 L 32 12 M 22 22 L 32 12 L 42 22" fill="none" stroke="#3b82f6" stroke-width="4"/></svg>"##,
    ),
    (
        "undo",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 24 20 L 12 30 L 24 40" fill="none" stroke="#111111" stroke-width="4"/><path d="M 14 30 L 38 30 A 14 14 0 0 1 38 52 L 26 52" fill="none" stroke="#3b82f6" stroke-width="4"/></svg>"##,
    ),
    (
        "redo",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 40 20 L 52 30 L 40 40" fill="none" stroke="#111111" stroke-width="4"/><path d="M 50 30 L 26 30 A 14 14 0 0 0 26 52 L 38 52" fill="none" stroke="#3b82f6" stroke-width="4"/></svg>"##,
    ),
    (
        "mesh",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 14 L 52 14 L 52 50 L 12 50 Z M 12 14 L 52 50 M 52 14 L 12 50 M 32 14 L 32 50 M 12 32 L 52 32" fill="none" stroke="#3b82f6" stroke-width="2.5"/><path d="M 12 14 L 52 14 L 52 50 L 12 50 Z" fill="none" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "physics",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="6" fill="#3b82f6"/><path d="M 12 32 A 20 10 0 1 0 52 32 A 20 10 0 1 0 12 32 Z" fill="none" stroke="#111111" stroke-width="3"/><path d="M 32 12 A 10 20 0 1 0 32 52 A 10 20 0 1 0 32 12 Z" fill="none" stroke="#3b82f6" stroke-width="3"/></svg>"##,
    ),
    (
        "prep",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 L 32 14 L 50 48 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 22 40 L 42 40" fill="none" stroke="#3b82f6" stroke-width="3.5"/></svg>"##,
    ),
    (
        "eye",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 32 Q 32 12 56 32 Q 32 52 8 32 Z" fill="none" stroke="#111111" stroke-width="4"/><circle cx="32" cy="32" r="8" fill="#3b82f6"/></svg>"##,
    ),
    (
        "suppress",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 32 Q 32 12 56 32 Q 32 52 8 32 Z" fill="none" stroke="#94a3b8" stroke-width="3.5"/><path d="M 14 50 L 50 14" fill="none" stroke="#111111" stroke-width="4"/></svg>"##,
    ),
    (
        "folder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 18 L 26 18 L 32 24 L 56 24 L 56 50 L 8 50 Z" fill="#cbd5e1" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "origin",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 20 44 L 20 14 M 20 44 L 50 44 M 20 44 L 10 54" fill="none" stroke="#3b82f6" stroke-width="3.5"/><circle cx="20" cy="44" r="5" fill="#111111"/></svg>"##,
    ),
    (
        "plane",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 38 L 26 16 L 54 24 L 38 48 Z" fill="#93c5fd" stroke="#3b82f6" stroke-width="3"/></svg>"##,
    ),
    (
        "point",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="7" fill="#3b82f6" stroke="#111111" stroke-width="3"/><path d="M 32 12 L 32 22 M 32 42 L 32 52 M 12 32 L 22 32 M 42 32 L 52 32" fill="none" stroke="#94a3b8" stroke-width="2.5"/></svg>"##,
    ),
    (
        "surface",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 42 Q 24 14 38 28 T 54 20 L 54 44 Q 40 52 26 38 T 10 48 Z" fill="#93c5fd" stroke="#3b82f6" stroke-width="3"/></svg>"##,
    ),
    (
        "trim",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 46 L 52 18" fill="none" stroke="#111111" stroke-width="4"/><path d="M 18 16 L 46 48" fill="none" stroke="#3b82f6" stroke-width="3.5" stroke-dasharray="6 4"/></svg>"##,
    ),
    (
        "offset",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 44 Q 32 20 52 44" fill="none" stroke="#111111" stroke-width="3.5"/><path d="M 12 28 Q 32 4 52 28" fill="none" stroke="#3b82f6" stroke-width="3.5"/></svg>"##,
    ),
    (
        "move",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 32 54 M 10 32 L 54 32" fill="none" stroke="#3b82f6" stroke-width="3.5"/><path d="M 26 16 L 32 10 L 38 16 M 26 48 L 32 54 L 38 48 M 16 26 L 10 32 L 16 38 M 48 26 L 54 32 L 48 38" fill="none" stroke="#111111" stroke-width="3"/></svg>"##,
    ),
    (
        "mirror",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 32 54" fill="none" stroke="#3b82f6" stroke-width="3" stroke-dasharray="5 4"/><path d="M 12 20 L 26 28 L 26 46 L 12 46 Z" fill="#cbd5e1" stroke="#111111" stroke-width="2.5"/><path d="M 52 20 L 38 28 L 38 46 L 52 46 Z" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "pattern",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="12" y="12" width="16" height="16" fill="#3b82f6" stroke="#111111" stroke-width="2.5"/><rect x="36" y="12" width="16" height="16" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/><rect x="12" y="36" width="16" height="16" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/><rect x="36" y="36" width="16" height="16" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "section",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 18 L 32 18 L 32 48 L 12 48 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 32 10 L 32 54" fill="none" stroke="#3b82f6" stroke-width="4"/></svg>"##,
    ),
    (
        "table",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="10" y="14" width="44" height="36" fill="#cbd5e1" stroke="#111111" stroke-width="3"/><path d="M 10 26 L 54 26 M 10 38 L 54 38 M 28 14 L 28 50" fill="none" stroke="#3b82f6" stroke-width="2.5"/></svg>"##,
    ),
    (
        "appearance",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="#93c5fd" stroke="#111111" stroke-width="3"/><circle cx="24" cy="24" r="6" fill="#3b82f6"/><circle cx="40" cy="26" r="5" fill="#cbd5e1"/><circle cx="34" cy="40" r="5" fill="#111111"/></svg>"##,
    ),
    (
        "view",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="10" y="18" width="32" height="28" rx="4" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 42 26 L 54 18 L 54 46 L 42 38 Z" fill="#3b82f6" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "select",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 12 L 48 34 L 33 37 L 42 52 L 35 55 L 26 40 L 16 48 Z" fill="#3b82f6" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "image",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="10" y="14" width="44" height="36" fill="#cbd5e1" stroke="#111111" stroke-width="3"/><circle cx="23" cy="25" r="4" fill="#3b82f6"/><path d="M 12 46 L 26 32 L 36 42 L 44 34 L 52 46 Z" fill="#93c5fd" stroke="#111111" stroke-width="2"/></svg>"##,
    ),
    (
        "link",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="12" y="24" width="22" height="16" rx="8" fill="none" stroke="#111111" stroke-width="3.5"/><rect x="30" y="24" width="22" height="16" rx="8" fill="none" stroke="#3b82f6" stroke-width="3.5"/></svg>"##,
    ),
    (
        "library",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="12" y="14" width="12" height="36" fill="#93c5fd" stroke="#111111" stroke-width="2.5"/><rect x="26" y="14" width="12" height="36" fill="#cbd5e1" stroke="#111111" stroke-width="2.5"/><rect x="40" y="14" width="12" height="36" fill="#3b82f6" stroke="#111111" stroke-width="2.5"/></svg>"##,
    ),
    (
        "project",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 L 50 48" fill="none" stroke="#3b82f6" stroke-width="4"/><path d="M 18 16 L 46 24" fill="none" stroke="#111111" stroke-width="3.5"/><path d="M 18 22 L 18 44 M 46 28 L 46 44" fill="none" stroke="#94a3b8" stroke-width="2.5" stroke-dasharray="4 3"/></svg>"##,
    ),
    (
        "warning",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 56 52 L 8 52 Z" fill="#93c5fd" stroke="#111111" stroke-width="3"/><path d="M 32 24 L 32 38" fill="none" stroke="#111111" stroke-width="4"/><circle cx="32" cy="45" r="2.5" fill="#111111"/></svg>"##,
    ),
    (
        "error",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="22" fill="#3b82f6" stroke="#111111" stroke-width="3"/><path d="M 22 22 L 42 42 M 42 22 L 22 42" fill="none" stroke="#111111" stroke-width="4"/></svg>"##,
    ),
];

static ICON_SET: IconSet = IconSet::new(IconData {
    role_names: ROLE_NAMES,
    role_source_hex: ROLE_HEX,
    palette: [LIGHT_PALETTE, DARK_PALETTE],
    accent_names: &[],
    accents: &[],
    accent_variants: &[],
    masters: MASTERS,
    aliases: &[
        ("midsurface", "surface", ""),
        ("as_built", "joint", ""),
        ("rigid_group", "component", ""),
        ("interference", "measure", ""),
        ("draft", "chamfer", ""),
        ("axis", "line", ""),
        ("sweep", "extrude", ""),
        ("loft", "surface", ""),
        ("press_pull", "extrude", ""),
        ("scale", "move", ""),
        ("align", "move", ""),
        ("ground", "origin", ""),
        ("motion", "revolve", ""),
        ("contact", "combine", ""),
        ("zebra", "surface", ""),
        ("curvature", "arc", ""),
        ("config", "table", ""),
        ("spline", "arc", ""),
        ("polygon", "rect", ""),
        ("slot", "rect", ""),
        ("ellipse", "circle", ""),
        ("extend", "line", ""),
        ("break", "trim", ""),
        ("copy", "pattern", ""),
        ("horizontal_vertical", "constrain", ""),
        ("coincident", "point", ""),
        ("tangent", "arc", ""),
        ("equal", "dimension", ""),
        ("parallel", "offset", ""),
        ("perpendicular", "constrain", ""),
        ("plus", "point", ""),
    ],
    icon_accents: &[],
    danger_accent: "",
});

fn draw_transport(p: &Painter, c: Pos2, what: &str, col: Color32) {
    let s = 4.5;
    match what {
        "first" => {
            p.line_segment([pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)], Stroke::new(1.5, col));
            p.add(egui::Shape::convex_polygon(
                vec![pos2(c.x - s + 2.0, c.y), pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)],
                col,
                Stroke::NONE,
            ));
        }
        "back" => {
            p.add(egui::Shape::convex_polygon(
                vec![pos2(c.x - s, c.y), pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)],
                col,
                Stroke::NONE,
            ));
        }
        "forward" | "play" => {
            p.add(egui::Shape::convex_polygon(
                vec![pos2(c.x + s, c.y), pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)],
                col,
                Stroke::NONE,
            ));
        }
        "pause" => {
            p.rect_filled(Rect::from_center_size(pos2(c.x - 2.5, c.y), vec2(2.2, s * 2.0)), 0.5, col);
            p.rect_filled(Rect::from_center_size(pos2(c.x + 2.5, c.y), vec2(2.2, s * 2.0)), 0.5, col);
        }
        _ => {
            p.line_segment([pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)], Stroke::new(1.5, col));
            p.add(egui::Shape::convex_polygon(
                vec![pos2(c.x + s - 2.0, c.y), pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)],
                col,
                Stroke::NONE,
            ));
        }
    }
}

fn draw_caption(ui: &egui::Ui, c: Caption, _maximized: bool, at: Pos2, s: Stroke) {
    let p = ui.painter();
    match c {
        Caption::Minimize => {
            p.line_segment([pos2(at.x - 4.0, at.y), pos2(at.x + 4.0, at.y)], s);
        }
        Caption::Maximize => {
            p.rect_stroke(Rect::from_center_size(at, vec2(8.0, 8.0)), 0.0, s, egui::StrokeKind::Inside);
        }
        Caption::Close => {
            p.line_segment([pos2(at.x - 4.0, at.y - 4.0), pos2(at.x + 4.0, at.y + 4.0)], s);
            p.line_segment([pos2(at.x + 4.0, at.y - 4.0), pos2(at.x - 4.0, at.y + 4.0)], s);
        }
    }
}

fn draw_badge(p: &Painter, r: Rect, _name: &str, c: Color32) {
    p.circle_filled(r.center(), (r.width().min(r.height()) * 0.35).max(2.0), c);
}

fn draw_pin(p: &Painter, r: Rect, on: bool, col: Color32) {
    let rad = (r.width().min(r.height()) * 0.32).max(2.5);
    if on {
        p.circle_filled(r.center(), rad, col);
    } else {
        p.circle_stroke(r.center(), rad, Stroke::new(1.2, col));
    }
}

fn draw_cross(p: &Painter, r: Rect, s: Stroke) {
    p.line_segment([r.left_top(), r.right_bottom()], s);
    p.line_segment([r.right_top(), r.left_bottom()], s);
}

fn draw_breadcrumb(p: &Painter, c: Pos2, col: Color32) {
    let s = Stroke::new(1.3, col);
    p.line_segment([pos2(c.x - 2.0, c.y - 3.5), pos2(c.x + 2.0, c.y)], s);
    p.line_segment([pos2(c.x + 2.0, c.y), pos2(c.x - 2.0, c.y + 3.5)], s);
}

fn draw_axis_tip(p: &Painter, _center: Pos2, name: &str, _dir: [f64; 3], tip: Pos2, _depth: f64, hovered: bool, t: Tokens, scale: f32) {
    let r = (9.0 * scale).max(6.0);
    let fill = if hovered { t.accent } else { t.panel };
    p.circle_filled(tip, r, fill);
    p.circle_stroke(tip, r, Stroke::new(1.0, t.border));
    p.text(tip, egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(10.0 * scale), t.text);
}

fn draw_pointer(p: &Painter, tip: Pos2) {
    p.circle_filled(tip, 3.0, Tokens::get().accent);
}

fn draw_brand_mark(p: &Painter, c: Pos2, h: f32, col: Color32) {
    let r = (h * 0.4).max(4.0);
    p.rect_stroke(Rect::from_center_size(c, vec2(r * 2.0, r * 2.0)), 2.0, Stroke::new(1.5, col), egui::StrokeKind::Inside);
}

static GLYPHS: Glyphs = Glyphs {
    transport: draw_transport,
    caption: draw_caption,
    badge: draw_badge,
    pin: draw_pin,
    cross: draw_cross,
    breadcrumb: draw_breadcrumb,
    axis_tip: draw_axis_tip,
    axis_radius: 10.0,
    pointer: draw_pointer,
    brand_mark: draw_brand_mark,
};

static INIT: Once = Once::new();

/// Install the geometric icon set and glyph painters into `solidcraft-ui-kit` once per process.
pub fn install_embed_look() {
    INIT.call_once(|| {
        solidcraft_ui_kit::icons::install(&ICON_SET);
        glyphs::install(&GLYPHS);
    });
}
