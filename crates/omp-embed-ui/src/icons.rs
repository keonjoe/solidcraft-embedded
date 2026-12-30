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

// Master colours are the role source colours of the look's palette, so that themes apply:
//   currentColor -> line (primary stroke)
//   #236ead -> active-3 (accent stroke and fill)
//   #6f879c -> guide (muted stroke)

const MASTERS: &[(&str, &str, &str)] = &[
    (
        "placeholder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 20 L 32 10 L 50 20 L 50 44 L 32 54 L 14 44 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 14 20 L 32 30 L 50 20 M 32 30 L 32 54" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "sketch",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 14 L 50 14 L 50 50 L 10 50 Z" fill="none" stroke="#236ead" stroke-width="3.5"/><path d="M 18 42 L 42 18 L 48 24 L 24 48 L 16 50 Z" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "line",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 50 L 52 14" fill="none" stroke="currentColor" stroke-width="4"/><circle cx="12" cy="50" r="5" fill="#236ead"/><circle cx="52" cy="14" r="5" fill="#236ead"/></svg>"##,
    ),
    (
        "rect",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 52 16 L 52 48 L 12 48 Z" fill="none" stroke="currentColor" stroke-width="3.5"/><circle cx="12" cy="16" r="4" fill="#236ead"/><circle cx="52" cy="48" r="4" fill="#236ead"/></svg>"##,
    ),
    (
        "circle",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="none" stroke="currentColor" stroke-width="3.5"/><circle cx="32" cy="32" r="4" fill="#236ead"/></svg>"##,
    ),
    (
        "arc",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 A 34 34 0 0 1 50 14" fill="none" stroke="currentColor" stroke-width="4"/><circle cx="14" cy="48" r="4.5" fill="#236ead"/><circle cx="50" cy="14" r="4.5" fill="#236ead"/></svg>"##,
    ),
    (
        "dimension",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 12 48 M 52 16 L 52 48 M 12 32 L 52 32" fill="none" stroke="#236ead" stroke-width="3.5"/><path d="M 20 26 L 12 32 L 20 38 M 44 26 L 52 32 L 44 38" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "constrain",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 46 L 50 46 M 18 16 L 18 46" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 18 34 L 30 34 L 30 46" fill="none" stroke="#236ead" stroke-width="3"/></svg>"##,
    ),
    (
        "finish",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="22" fill="#236ead"/><path d="M 20 33 L 28 41 L 45 23" fill="none" stroke="currentColor" stroke-width="4.5"/></svg>"##,
    ),
    (
        "extrude",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 44 L 32 54 L 50 44 L 32 34 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 14 22 L 32 32 L 50 22 L 32 12 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 14 22 L 14 44 M 50 22 L 50 44 M 32 32 L 32 54" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 32 22 L 32 6 M 26 12 L 32 6 L 38 12" fill="none" stroke="#236ead" stroke-width="3.5"/></svg>"##,
    ),
    (
        "revolve",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 8 L 32 56" fill="none" stroke="#236ead" stroke-width="3"/><path d="M 16 20 L 48 20 L 44 46 L 20 46 Z" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "box",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 20 L 32 10 L 52 20 L 52 44 L 32 54 L 12 44 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 12 20 L 32 30 L 52 20 M 32 30 L 32 54" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "cylinder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 18 L 16 46 A 16 8 0 0 0 48 46 L 48 18 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 16 18 A 16 8 0 0 1 48 18 A 16 8 0 0 1 16 18 Z" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "sphere",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="21" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 11 32 A 21 8 0 0 0 53 32" fill="none" stroke="#236ead" stroke-width="2.5"/></svg>"##,
    ),
    (
        "hole",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 18 L 52 18 L 52 50 L 12 50 Z" fill="none" stroke="currentColor" stroke-width="3"/><circle cx="32" cy="34" r="10" fill="#236ead" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "fillet",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 50 L 14 26 Q 14 14 26 14 L 50 14" fill="none" stroke="#236ead" stroke-width="5"/><path d="M 14 26 L 14 14 L 26 14" fill="none" stroke="#6f879c" stroke-width="2.5"/></svg>"##,
    ),
    (
        "chamfer",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 50 L 14 28 L 28 14 L 50 14" fill="none" stroke="#236ead" stroke-width="5"/><path d="M 14 28 L 14 14 L 28 14" fill="none" stroke="#6f879c" stroke-width="2.5"/></svg>"##,
    ),
    (
        "shell",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 52 16 L 52 50 L 12 50 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 20 24 L 44 24 L 44 42 L 20 42 Z" fill="none" stroke="#236ead" stroke-width="3"/></svg>"##,
    ),
    (
        "combine",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 16 L 38 16 L 38 42 L 12 42 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 26 24 L 52 24 L 52 50 L 26 50 Z" fill="#236ead" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "component",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 22 L 28 14 L 44 22 L 44 40 L 28 48 L 12 40 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 30 30 L 44 22 L 54 28 L 54 44 L 40 52 L 30 46 Z" fill="#236ead" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "joint",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="22" cy="32" r="12" fill="none" stroke="currentColor" stroke-width="3.5"/><circle cx="42" cy="32" r="12" fill="none" stroke="#236ead" stroke-width="3.5"/><circle cx="32" cy="32" r="4" fill="#236ead"/></svg>"##,
    ),
    (
        "material",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 32 12 A 20 20 0 0 1 52 32 L 32 32 Z" fill="#236ead"/></svg>"##,
    ),
    (
        "params",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 18 L 48 18 M 16 32 L 48 32 M 16 46 L 48 46" fill="none" stroke="currentColor" stroke-width="3.5"/><circle cx="26" cy="18" r="5" fill="#236ead"/><circle cx="40" cy="32" r="5" fill="#236ead"/><circle cx="22" cy="46" r="5" fill="#236ead"/></svg>"##,
    ),
    (
        "measure",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 38 L 44 12 L 54 24 L 20 50 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 22 29 L 27 35 M 31 22 L 36 28 M 40 15 L 45 21" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "import",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 40 L 14 52 L 50 52 L 50 40" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 32 12 L 32 42 M 22 32 L 32 42 L 42 32" fill="none" stroke="#236ead" stroke-width="4"/></svg>"##,
    ),
    (
        "export",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 40 L 14 52 L 50 52 L 50 40" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 32 42 L 32 12 M 22 22 L 32 12 L 42 22" fill="none" stroke="#236ead" stroke-width="4"/></svg>"##,
    ),
    (
        "undo",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 24 20 L 12 30 L 24 40" fill="none" stroke="currentColor" stroke-width="4"/><path d="M 14 30 L 38 30 A 14 14 0 0 1 38 52 L 26 52" fill="none" stroke="#236ead" stroke-width="4"/></svg>"##,
    ),
    (
        "redo",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 40 20 L 52 30 L 40 40" fill="none" stroke="currentColor" stroke-width="4"/><path d="M 50 30 L 26 30 A 14 14 0 0 0 26 52 L 38 52" fill="none" stroke="#236ead" stroke-width="4"/></svg>"##,
    ),
    (
        "mesh",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 14 L 52 14 L 52 50 L 12 50 Z M 12 14 L 52 50 M 52 14 L 12 50 M 32 14 L 32 50 M 12 32 L 52 32" fill="none" stroke="#236ead" stroke-width="2.5"/><path d="M 12 14 L 52 14 L 52 50 L 12 50 Z" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "physics",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="6" fill="#236ead"/><path d="M 12 32 A 20 10 0 1 0 52 32 A 20 10 0 1 0 12 32 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 32 12 A 10 20 0 1 0 32 52 A 10 20 0 1 0 32 12 Z" fill="none" stroke="#236ead" stroke-width="3"/></svg>"##,
    ),
    (
        "prep",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 L 32 14 L 50 48 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 22 40 L 42 40" fill="none" stroke="#236ead" stroke-width="3.5"/></svg>"##,
    ),
    (
        "eye",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 32 Q 32 12 56 32 Q 32 52 8 32 Z" fill="none" stroke="currentColor" stroke-width="4"/><circle cx="32" cy="32" r="8" fill="#236ead"/></svg>"##,
    ),
    (
        "suppress",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 32 Q 32 12 56 32 Q 32 52 8 32 Z" fill="none" stroke="#6f879c" stroke-width="3.5"/><path d="M 14 50 L 50 14" fill="none" stroke="currentColor" stroke-width="4"/></svg>"##,
    ),
    (
        "folder",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 18 L 26 18 L 32 24 L 56 24 L 56 50 L 8 50 Z" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "origin",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 20 44 L 20 14 M 20 44 L 50 44 M 20 44 L 10 54" fill="none" stroke="#236ead" stroke-width="3.5"/><circle cx="20" cy="44" r="5" fill="currentColor"/></svg>"##,
    ),
    (
        "plane",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 38 L 26 16 L 54 24 L 38 48 Z" fill="none" stroke="#236ead" stroke-width="3"/></svg>"##,
    ),
    (
        "point",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="7" fill="#236ead" stroke="currentColor" stroke-width="3"/><path d="M 32 12 L 32 22 M 32 42 L 32 52 M 12 32 L 22 32 M 42 32 L 52 32" fill="none" stroke="#6f879c" stroke-width="2.5"/></svg>"##,
    ),
    (
        "surface",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 42 Q 24 14 38 28 Q 48 36 54 20 L 54 44 Q 40 52 26 38 Q 18 32 10 48 Z" fill="none" stroke="#236ead" stroke-width="3"/></svg>"##,
    ),
    (
        "trim",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 46 L 52 18" fill="none" stroke="currentColor" stroke-width="4"/><path d="M 18 16 L 46 48" fill="none" stroke="#236ead" stroke-width="3.5" stroke-dasharray="6 4"/></svg>"##,
    ),
    (
        "offset",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 44 Q 32 20 52 44" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 12 28 Q 32 4 52 28" fill="none" stroke="#236ead" stroke-width="3.5"/></svg>"##,
    ),
    (
        "move",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 32 54 M 10 32 L 54 32" fill="none" stroke="#236ead" stroke-width="3.5"/><path d="M 26 16 L 32 10 L 38 16 M 26 48 L 32 54 L 38 48 M 16 26 L 10 32 L 16 38 M 48 26 L 54 32 L 48 38" fill="none" stroke="currentColor" stroke-width="3"/></svg>"##,
    ),
    (
        "mirror",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 32 54" fill="none" stroke="#236ead" stroke-width="3" stroke-dasharray="5 4"/><path d="M 12 20 L 26 28 L 26 46 L 12 46 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 52 20 L 38 28 L 38 46 L 52 46 Z" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "pattern",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 12 L 28 12 L 28 28 L 12 28 Z" fill="#236ead" stroke="currentColor" stroke-width="2.5"/><path d="M 36 12 L 52 12 L 52 28 L 36 28 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 12 36 L 28 36 L 28 52 L 12 52 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 36 36 L 52 36 L 52 52 L 36 52 Z" fill="none" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "section",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 18 L 32 18 L 32 48 L 12 48 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 32 10 L 32 54" fill="none" stroke="#236ead" stroke-width="4"/></svg>"##,
    ),
    (
        "table",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 14 L 54 14 L 54 50 L 10 50 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 10 26 L 54 26 M 10 38 L 54 38 M 28 14 L 28 50" fill="none" stroke="#236ead" stroke-width="2.5"/></svg>"##,
    ),
    (
        "appearance",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="20" fill="none" stroke="currentColor" stroke-width="3"/><circle cx="24" cy="24" r="6" fill="#236ead"/><circle cx="40" cy="26" r="5" fill="none"/><circle cx="34" cy="40" r="5" fill="currentColor"/></svg>"##,
    ),
    (
        "view",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 18 L 42 18 L 42 46 L 10 46 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 42 26 L 54 18 L 54 46 L 42 38 Z" fill="#236ead" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "select",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 12 L 48 34 L 33 37 L 42 52 L 35 55 L 26 40 L 16 48 Z" fill="#236ead" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "image",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 14 L 54 14 L 54 50 L 10 50 Z" fill="none" stroke="currentColor" stroke-width="3"/><circle cx="23" cy="25" r="4" fill="#236ead"/><path d="M 12 46 L 26 32 L 36 42 L 44 34 L 52 46 Z" fill="none" stroke="currentColor" stroke-width="2"/></svg>"##,
    ),
    (
        "link",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 24 L 34 24 L 34 40 L 12 40 Z" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 30 24 L 52 24 L 52 40 L 30 40 Z" fill="none" stroke="#236ead" stroke-width="3.5"/></svg>"##,
    ),
    (
        "library",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 14 L 24 14 L 24 50 L 12 50 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 26 14 L 38 14 L 38 50 L 26 50 Z" fill="none" stroke="currentColor" stroke-width="2.5"/><path d="M 40 14 L 52 14 L 52 50 L 40 50 Z" fill="#236ead" stroke="currentColor" stroke-width="2.5"/></svg>"##,
    ),
    (
        "project",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 48 L 50 48" fill="none" stroke="#236ead" stroke-width="4"/><path d="M 18 16 L 46 24" fill="none" stroke="currentColor" stroke-width="3.5"/><path d="M 18 22 L 18 44 M 46 28 L 46 44" fill="none" stroke="#6f879c" stroke-width="2.5" stroke-dasharray="4 3"/></svg>"##,
    ),
    (
        "warning",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 56 52 L 8 52 Z" fill="none" stroke="currentColor" stroke-width="3"/><path d="M 32 24 L 32 38" fill="none" stroke="currentColor" stroke-width="4"/><circle cx="32" cy="45" r="2.5" fill="currentColor"/></svg>"##,
    ),
    (
        "error",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="22" fill="#236ead" stroke="currentColor" stroke-width="3"/><path d="M 22 22 L 42 42 M 42 22 L 22 42" fill="none" stroke="currentColor" stroke-width="4"/></svg>"##,
    ),
    (
        "chevron",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 18 26 L 32 40 L 46 26" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "chevron_right",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 26 18 L 40 32 L 26 46" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "close",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 18 18 L 46 46 M 46 18 L 18 46" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "add",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 14 L 32 50 M 14 32 L 50 32" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "check",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 34 L 26 46 L 50 18" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "delete",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 20 L 50 20 M 26 20 L 26 14 L 38 14 L 38 20 M 20 20 L 23 52 L 41 52 L 44 20" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 28 28 L 28 44 M 36 28 L 36 44" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "save",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 14 L 42 14 L 50 22 L 50 50 L 14 50 Z" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 22 50 L 22 36 L 42 36 L 42 50 M 22 14 L 22 24 L 36 24" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "home",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 32 L 32 14 L 52 32 M 18 28 L 18 50 L 46 50 L 46 28" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "fit",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 24 L 12 12 L 24 12 M 40 12 L 52 12 L 52 24 M 52 40 L 52 52 L 40 52 M 24 52 L 12 52 L 12 40" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 24 24 L 40 24 L 40 40 L 24 40 Z" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "zoom",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 28 12 A 16 16 0 1 0 28 44 A 16 16 0 1 0 28 12 M 40 40 L 52 52" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 20 28 L 36 28 M 28 20 L 28 36" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "pan",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 32 54 M 10 32 L 54 32" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 25 17 L 32 10 L 39 17 M 25 47 L 32 54 L 39 47 M 17 25 L 10 32 L 17 39 M 47 25 L 54 32 L 47 39" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "orbit",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 50 32 A 18 18 0 1 1 41 16" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 40 8 L 42 17 L 33 20" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "settings",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 20 L 52 20 M 12 44 L 52 44" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 24 14 L 24 26 M 40 38 L 40 50" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "search",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 28 12 A 16 16 0 1 0 28 44 A 16 16 0 1 0 28 12 M 40 40 L 52 52" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "help",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 22 22 C 24 10 44 12 42 25 C 41 32 32 31 32 40" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 32 50 L 32 51" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "sweep",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 50 C 12 24 30 40 36 24 C 40 14 46 14 52 14" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 6 44 L 18 44 L 18 56 L 6 56 Z" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "loft",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 16 16 L 48 16 M 16 16 C 24 30 10 40 10 50 M 48 16 C 40 30 54 40 54 50" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 10 50 C 20 58 44 58 54 50" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "coil",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 18 14 C 50 10 50 26 18 24 C 50 22 50 38 18 36 C 50 34 50 50 18 48" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 18 14 L 18 54" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "torus",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 32 C 8 14 56 14 56 32 C 56 50 8 50 8 32 Z" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 22 30 C 26 40 38 40 42 30 M 25 34 C 29 28 35 28 39 34" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "cone",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 32 10 L 14 48 M 32 10 L 50 48" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 14 48 C 14 56 50 56 50 48 C 50 40 14 40 14 48" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "thread",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 22 10 L 22 54 M 42 10 L 42 54" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 22 18 L 42 24 M 22 30 L 42 36 M 22 42 L 42 48" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "rib",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 14 L 14 50 L 50 50" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 14 24 L 40 50" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "weld",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 8 42 L 56 42 M 32 14 L 32 42" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 20 42 L 32 28 L 44 42" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "flange",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 12 48 L 40 48 C 48 48 48 44 48 38 L 48 14" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 12 56 L 40 56 C 52 56 56 50 56 38 L 56 14" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "camera",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 10 22 L 22 22 L 26 16 L 38 16 L 42 22 L 54 22 L 54 48 L 10 48 Z" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 32 26 A 9 9 0 1 0 32 44 A 9 9 0 1 0 32 26" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "light",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 26 46 L 38 46 M 28 52 L 36 52 M 26 40 C 14 30 18 12 32 12 C 46 12 50 30 38 40 Z" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
    (
        "text",
        "large",
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path d="M 14 16 L 50 16 M 32 16 L 32 50" fill="none" stroke="currentColor" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/><path d="M 24 50 L 40 50" fill="none" stroke="#236ead" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
    ),
];

const ALIASES: &[(&str, &str, &str)] = &[
    ("accessibility", "measure", ""),
    ("activate", "redo", ""),
    ("agent_chat", "physics", ""),
    ("agent_link", "physics", ""),
    ("airfoil", "arc", ""),
    ("align", "move", ""),
    ("ambient_occlusion", "view", ""),
    ("arc3", "arc", ""),
    ("arc_center", "arc", ""),
    ("arc_slot", "arc", ""),
    ("arc_slot_center", "arc", ""),
    ("arc_tangent", "arc", ""),
    ("as_built", "joint", ""),
    ("assistant", "physics", ""),
    ("auto_constrain", "constrain", ""),
    ("axis", "line", ""),
    ("axis_edge", "line", ""),
    ("axis_normal_to_face", "line", ""),
    ("axis_through_cylinder", "line", ""),
    ("axis_two_planes", "line", ""),
    ("axis_two_points", "point", ""),
    ("bendtable", "flange", ""),
    ("blend", "arc", ""),
    ("blend_surface", "surface", ""),
    ("body", "box", ""),
    ("bom", "table", ""),
    ("boss", "component", ""),
    ("boundary", "box", ""),
    ("boundary_fill", "box", ""),
    ("bounding_solid", "box", ""),
    ("break", "trim", ""),
    ("briefcase", "folder", ""),
    ("bug_report", "warning", ""),
    ("c_coincident", "point", ""),
    ("c_collinear", "constrain", ""),
    ("c_concentric", "constrain", ""),
    ("c_equal", "constrain", ""),
    ("c_fix", "constrain", ""),
    ("c_group", "constrain", ""),
    ("c_horizontal", "constrain", ""),
    ("c_hv", "constrain", ""),
    ("c_midpoint", "point", ""),
    ("c_parallel", "constrain", ""),
    ("c_perpendicular", "constrain", ""),
    ("c_pierce", "constrain", ""),
    ("c_polygon", "constrain", ""),
    ("c_smooth", "constrain", ""),
    ("c_symmetry", "constrain", ""),
    ("c_tangent", "constrain", ""),
    ("c_vertical", "constrain", ""),
    ("cam", "mesh", ""),
    ("canvas", "image", ""),
    ("capture", "image", ""),
    ("center_of_mass", "measure", ""),
    ("centerline", "line", ""),
    ("chain", "line", ""),
    ("checkpoint", "point", ""),
    ("circle2", "circle", ""),
    ("circle3", "circle", ""),
    ("circle_tt", "circle", ""),
    ("circle_ttt", "circle", ""),
    ("collision_auto", "combine", ""),
    ("colored_components", "table", ""),
    ("compare", "measure", ""),
    ("compute", "redo", ""),
    ("configuration_table", "table", ""),
    ("conic", "arc", ""),
    ("constrainer", "constrain", ""),
    ("constraint_angle", "constrain", ""),
    ("constraint_concentric", "constrain", ""),
    ("constraint_distance", "constrain", ""),
    ("constraint_flush", "constrain", ""),
    ("constraint_insert", "constrain", ""),
    ("constraint_mate", "constrain", ""),
    ("constraint_parallel", "constrain", ""),
    ("constraint_perpendicular", "constrain", ""),
    ("constraint_point_on_axis", "point", ""),
    ("constraint_tangent", "constrain", ""),
    ("construction", "line", ""),
    ("construction_line", "line", ""),
    ("construction_line_angle", "line", ""),
    ("construction_line_bisector", "line", ""),
    ("construction_line_horizontal", "line", ""),
    ("construction_line_parallel", "line", ""),
    ("construction_line_perpendicular", "line", ""),
    ("construction_line_tangent_at", "line", ""),
    ("construction_line_tangent_external", "line", ""),
    ("construction_line_tangent_two", "line", ""),
    ("construction_line_vertical", "line", ""),
    ("contact_all", "combine", ""),
    ("contact_new", "combine", ""),
    ("contact_off", "combine", ""),
    ("contact_sets", "combine", ""),
    ("continuity", "surface", ""),
    ("convert_sheet", "flange", ""),
    ("copy", "pattern", ""),
    ("corner_join", "flange", ""),
    ("curvature_comb", "measure", ""),
    ("curvature_map", "measure", ""),
    ("cut", "trim", ""),
    ("decal", "image", ""),
    ("delete_face", "delete", ""),
    ("disclosure_closed", "chevron_right", ""),
    ("disclosure_open", "chevron", ""),
    ("discord", "help", ""),
    ("display", "view", ""),
    ("document_browser", "folder", ""),
    ("dogbone", "combine", ""),
    ("dome", "sphere", ""),
    ("dots", "settings", ""),
    ("draft", "cone", ""),
    ("draft_analysis", "measure", ""),
    ("drag_assembly", "select", ""),
    ("drag_joint", "joint", ""),
    ("drag_none", "select", ""),
    ("drag_scope_assembly", "select", ""),
    ("drag_scope_joint", "joint", ""),
    ("drag_scope_none", "select", ""),
    ("drag_scope_subassembly", "select", ""),
    ("drag_subassembly", "select", ""),
    ("drawing_align_annotations", "sketch", ""),
    ("drawing_align_views", "view", ""),
    ("drawing_auto_balloon", "table", ""),
    ("drawing_balloon", "table", ""),
    ("drawing_base_view", "view", ""),
    ("drawing_centre_line", "sketch", ""),
    ("drawing_centre_mark", "sketch", ""),
    ("drawing_chamfer_note", "dimension", ""),
    ("drawing_check", "sketch", ""),
    ("drawing_datum", "sketch", ""),
    ("drawing_detail_circle", "sketch", ""),
    ("drawing_detail_rect", "sketch", ""),
    ("drawing_detail_view", "view", ""),
    ("drawing_dimension", "dimension", ""),
    ("drawing_dimension_chain", "dimension", ""),
    ("drawing_dimension_suggest", "dimension", ""),
    ("drawing_dimension_tidy", "dimension", ""),
    ("drawing_edit_table", "table", ""),
    ("drawing_gdt", "sketch", ""),
    ("drawing_hatch", "sketch", ""),
    ("drawing_hole_callout", "dimension", ""),
    ("drawing_image", "sketch", ""),
    ("drawing_issue_revision", "sketch", ""),
    ("drawing_leader", "text", ""),
    ("drawing_model_dimensions", "dimension", ""),
    ("drawing_note", "text", ""),
    ("drawing_parts_list", "table", ""),
    ("drawing_parts_renumber", "sketch", ""),
    ("drawing_print", "export", ""),
    ("drawing_projected_view", "view", ""),
    ("drawing_replace_model", "sketch", ""),
    ("drawing_resources", "sketch", ""),
    ("drawing_revision", "sketch", ""),
    ("drawing_revision_table", "table", ""),
    ("drawing_revision_tag", "sketch", ""),
    ("drawing_section_view", "view", ""),
    ("drawing_sheet_sketch", "sketch", ""),
    ("drawing_space_annotations", "sketch", ""),
    ("drawing_surface_texture", "sketch", ""),
    ("drawing_update", "sketch", ""),
    ("drawing_view_auxiliary", "view", ""),
    ("drawing_view_break", "view", ""),
    ("drawing_view_copy_to_sheet", "view", ""),
    ("drawing_view_draft", "view", ""),
    ("drawing_view_flat_pattern", "view", ""),
    ("drawing_view_move_to_sheet", "view", ""),
    ("drawing_view_pictorial", "view", ""),
    ("drawing_weld", "weld", ""),
    ("drive", "joint", ""),
    ("dxf", "import", ""),
    ("edge_continuity", "measure", ""),
    ("edit", "sketch", ""),
    ("ellipse", "circle", ""),
    ("emboss", "extrude", ""),
    ("end_cap", "box", ""),
    ("end_cap_inward", "box", ""),
    ("end_cap_outward", "box", ""),
    ("end_plate", "box", ""),
    ("environment_map", "measure", ""),
    ("equation_curve", "arc", ""),
    ("eraser", "trim", ""),
    ("explode", "extrude", ""),
    ("export_tray", "export", ""),
    ("extend", "line", ""),
    ("extend_law", "line", ""),
    ("extrude_cut", "extrude", ""),
    ("face_offset_curve", "offset", ""),
    ("fastener", "library", ""),
    ("feature_group", "folder", ""),
    ("filter", "settings", ""),
    ("find_kinds", "zoom", ""),
    ("finger_joint", "joint", ""),
    ("finish_edit", "check", ""),
    ("fit_section", "section", ""),
    ("flat", "flange", ""),
    ("fold", "flange", ""),
    ("frame_cope", "box", ""),
    ("frame_member", "box", ""),
    ("frame_plate", "box", ""),
    ("frame_trim", "box", ""),
    ("gear", "library", ""),
    ("graph", "measure", ""),
    ("grid", "view", ""),
    ("ground", "origin", ""),
    ("ground_shadow", "view", ""),
    ("gusset", "box", ""),
    ("gusset_side_center", "box", ""),
    ("gusset_side_negative", "box", ""),
    ("gusset_side_positive", "box", ""),
    ("hem", "flange", ""),
    ("import_tray", "import", ""),
    ("include", "project", ""),
    ("infinite", "redo", ""),
    ("insert_mesh", "add", ""),
    ("insert_step", "import", ""),
    ("inspect", "zoom", ""),
    ("interference", "measure", ""),
    ("intersect", "combine", ""),
    ("intersection_curve", "combine", ""),
    ("iso_analysis", "measure", ""),
    ("iso_curve", "measure", ""),
    ("isolate", "eye", ""),
    ("jog", "flange", ""),
    ("joint_folder", "joint", ""),
    ("joint_origin", "joint", ""),
    ("kofi", "help", ""),
    ("line_mid", "line", ""),
    ("link_broken", "link", ""),
    ("lip", "component", ""),
    ("list", "table", ""),
    ("living_hinge", "component", ""),
    ("lookat", "fit", ""),
    ("merge_lines", "line", ""),
    ("mesh_body", "box", ""),
    ("mesh_export", "mesh", ""),
    ("mesh_import", "mesh", ""),
    ("mesh_reduce", "mesh", ""),
    ("midsurface", "box", ""),
    ("min_radius", "measure", ""),
    ("moon", "light", ""),
    ("morph", "box", ""),
    ("motion_link", "joint", ""),
    ("nav_settings", "settings", ""),
    ("new", "add", ""),
    ("normal", "move", ""),
    ("offset_face", "offset", ""),
    ("offset_one_side", "offset", ""),
    ("offset_surface", "offset", ""),
    ("offset_symmetric", "offset", ""),
    ("offset_two_sides", "offset", ""),
    ("open", "folder", ""),
    ("overhang_analysis", "measure", ""),
    ("panel_dock_bottom", "view", ""),
    ("panel_dock_left", "view", ""),
    ("panel_dock_right", "view", ""),
    ("panel_float", "view", ""),
    ("panel_popout", "view", ""),
    ("panel_reset_height", "view", ""),
    ("paste", "pattern", ""),
    ("patch", "box", ""),
    ("path_flange", "flange", ""),
    ("pattern_center", "pattern", ""),
    ("pattern_circ", "pattern", ""),
    ("pattern_flip", "pattern", ""),
    ("pattern_path", "pattern", ""),
    ("pattern_rect", "pattern", ""),
    ("perforate", "pattern", ""),
    ("perspective", "view", ""),
    ("pipe", "cylinder", ""),
    ("plane_along_path", "plane", ""),
    ("plane_angle", "plane", ""),
    ("plane_auto", "plane", ""),
    ("plane_axis_point", "point", ""),
    ("plane_midplane", "plane", ""),
    ("plane_perpendicular", "plane", ""),
    ("plane_square_to_line", "plane", ""),
    ("plane_tangent", "plane", ""),
    ("plane_three_points", "point", ""),
    ("plane_two_edges", "plane", ""),
    ("plastic_assign", "component", ""),
    ("plastic_rule", "component", ""),
    ("play", "redo", ""),
    ("plus", "add", ""),
    ("point_along_path", "point", ""),
    ("point_center", "point", ""),
    ("point_edge_plane", "point", ""),
    ("point_three_planes", "point", ""),
    ("point_two_edges", "point", ""),
    ("point_vertex", "point", ""),
    ("polygon", "rect", ""),
    ("polygon_circumscribed", "rect", ""),
    ("polygon_edge", "rect", ""),
    ("prefs_appearance", "settings", ""),
    ("prefs_assistant", "settings", ""),
    ("prefs_design", "settings", ""),
    ("prefs_general", "settings", ""),
    ("prefs_graphics", "settings", ""),
    ("prefs_layout", "settings", ""),
    ("prefs_mouse3d", "settings", ""),
    ("prefs_navigation", "settings", ""),
    ("prefs_pen", "settings", ""),
    ("prefs_plugins", "settings", ""),
    ("prefs_shortcuts", "settings", ""),
    ("prefs_sketch", "settings", ""),
    ("prefs_tools", "settings", ""),
    ("press_in_hardware", "library", ""),
    ("presspull", "extrude", ""),
    ("print_face", "image", ""),
    ("project_surface", "surface", ""),
    ("rack_pinion", "library", ""),
    ("reach", "measure", ""),
    ("rect3", "rect", ""),
    ("rect_center", "rect", ""),
    ("rect_edge_center", "rect", ""),
    ("rect_rounded", "rect", ""),
    ("refold", "flange", ""),
    ("refresh", "redo", ""),
    ("reload", "redo", ""),
    ("rename", "sketch", ""),
    ("render_all_shots", "camera", ""),
    ("render_appearance", "appearance", ""),
    ("render_aspect_frame", "camera", ""),
    ("render_backdrop", "camera", ""),
    ("render_cancel", "close", ""),
    ("render_check", "camera", ""),
    ("render_compare", "camera", ""),
    ("render_copy_look", "appearance", ""),
    ("render_environment", "camera", ""),
    ("render_execute", "camera", ""),
    ("render_export_image", "export", ""),
    ("render_exposure", "camera", ""),
    ("render_fit_product", "camera", ""),
    ("render_frame_guides", "camera", ""),
    ("render_from_material", "appearance", ""),
    ("render_ground", "camera", ""),
    ("render_image", "camera", ""),
    ("render_lens", "camera", ""),
    ("render_library", "camera", ""),
    ("render_light_area", "light", ""),
    ("render_light_by_highlight", "light", ""),
    ("render_light_point", "point", ""),
    ("render_light_spot", "light", ""),
    ("render_lighting_presets", "light", ""),
    ("render_output_size", "camera", ""),
    ("render_paint", "appearance", ""),
    ("render_pick_up", "appearance", ""),
    ("render_quality", "camera", ""),
    ("render_remove_override", "camera", ""),
    ("render_replace_all", "appearance", ""),
    ("render_results", "camera", ""),
    ("render_same_look", "appearance", ""),
    ("render_scene", "camera", ""),
    ("render_shot", "camera", ""),
    ("render_shots_strip", "camera", ""),
    ("render_solo_light", "light", ""),
    ("render_sun", "light", ""),
    ("render_transparent_background", "camera", ""),
    ("render_update_shot", "camera", ""),
    ("reorder", "move", ""),
    ("replace_face", "surface", ""),
    ("reset", "redo", ""),
    ("rest", "component", ""),
    ("restore", "component", ""),
    ("reverse_normal", "mirror", ""),
    ("revert", "redo", ""),
    ("review_mark", "check", ""),
    ("rigid_group", "joint", ""),
    ("rollback", "redo", ""),
    ("rotate_member", "revolve", ""),
    ("ruled", "box", ""),
    ("scale", "move", ""),
    ("screw", "thread", ""),
    ("select_bodies", "select", ""),
    ("select_components", "select", ""),
    ("select_faces_edges", "select", ""),
    ("select_features", "select", ""),
    ("select_parts", "select", ""),
    ("select_sketch", "select", ""),
    ("send", "export", ""),
    ("settings_keyboard", "settings", ""),
    ("settings_monitor", "settings", ""),
    ("settings_mouse", "settings", ""),
    ("settings_palette", "settings", ""),
    ("settings_plug", "settings", ""),
    ("settings_profile", "settings", ""),
    ("shaft_spline", "library", ""),
    ("sheet", "flange", ""),
    ("sheet_corner_butt", "flange", ""),
    ("sheet_corner_overlap", "flange", ""),
    ("sheet_corner_overlap_flipped", "flange", ""),
    ("sheet_rules", "flange", ""),
    ("sheet_tab", "flange", ""),
    ("shield", "warning", ""),
    ("silhouette", "view", ""),
    ("sketch3d", "sketch", ""),
    ("sketch_break", "sketch", ""),
    ("sketch_cancel", "sketch", ""),
    ("sketch_chamfer", "chamfer", ""),
    ("sketch_chamfer_angle", "chamfer", ""),
    ("sketch_chamfer_equal", "chamfer", ""),
    ("sketch_chamfer_two", "chamfer", ""),
    ("sketch_chamfer_two_distances", "chamfer", ""),
    ("sketch_circ_pattern", "pattern", ""),
    ("sketch_dxf", "sketch", ""),
    ("sketch_fillet", "fillet", ""),
    ("sketch_mirror", "mirror", ""),
    ("sketch_move", "move", ""),
    ("sketch_rect_pattern", "pattern", ""),
    ("sketch_scale", "move", ""),
    ("sketch_text", "text", ""),
    ("slot", "rect", ""),
    ("slot_center", "rect", ""),
    ("slot_overall", "rect", ""),
    ("snap", "origin", ""),
    ("snap_fit", "component", ""),
    ("sort_by", "settings", ""),
    ("spin", "redo", ""),
    ("spline", "arc", ""),
    ("spline_cv", "arc", ""),
    ("split", "trim", ""),
    ("split_body", "trim", ""),
    ("split_face", "trim", ""),
    ("spun", "revolve", ""),
    ("star", "point", ""),
    ("status_error", "warning", ""),
    ("status_pin", "point", ""),
    ("status_recovery", "warning", ""),
    ("status_warning", "warning", ""),
    ("stitch", "box", ""),
    ("stop", "redo", ""),
    ("style", "view", ""),
    ("style_hidden_edges", "view", ""),
    ("style_shaded", "view", ""),
    ("style_shaded_edges", "view", ""),
    ("style_translucent", "view", ""),
    ("style_wireframe", "view", ""),
    ("surface_blend", "surface", ""),
    ("surface_boundary", "surface", ""),
    ("surface_extend", "surface", ""),
    ("surface_extend_law", "surface", ""),
    ("surface_extrude", "extrude", ""),
    ("surface_fair", "surface", ""),
    ("surface_fillet", "fillet", ""),
    ("surface_loft", "loft", ""),
    ("surface_midsurface", "surface", ""),
    ("surface_morph", "surface", ""),
    ("surface_offset", "surface", ""),
    ("surface_offset_curve", "surface", ""),
    ("surface_patch", "surface", ""),
    ("surface_reverse_normal", "surface", ""),
    ("surface_revolve", "revolve", ""),
    ("surface_ruled", "surface", ""),
    ("surface_stitch", "surface", ""),
    ("surface_sweep", "sweep", ""),
    ("surface_thicken", "surface", ""),
    ("surface_trim", "surface", ""),
    ("surface_unstitch", "surface", ""),
    ("surface_untrim", "surface", ""),
    ("svg", "import", ""),
    ("swap", "move", ""),
    ("tab_slot", "combine", ""),
    ("thicken", "box", ""),
    ("timeline_1d", "redo", ""),
    ("timeline_2d", "redo", ""),
    ("timeline_play", "redo", ""),
    ("timeline_stop", "redo", ""),
    ("trace", "line", ""),
    ("turn_around", "move", ""),
    ("unfold", "flange", ""),
    ("unisolate", "eye", ""),
    ("unstitch", "trim", ""),
    ("untrim", "trim", ""),
    ("update", "redo", ""),
    ("web", "box", ""),
    ("wedge", "box", ""),
    ("weld_backing_run", "weld", ""),
    ("weld_both_sides", "weld", ""),
    ("weld_convert", "weld", ""),
    ("weld_corner_mitre", "weld", ""),
    ("weld_corner_wrap", "weld", ""),
    ("weld_define", "weld", ""),
    ("weld_end_rounded", "weld", ""),
    ("weld_end_square", "weld", ""),
    ("weld_end_tapered", "weld", ""),
    ("weld_extent_chain", "weld", ""),
    ("weld_extent_staggered", "weld", ""),
    ("weld_face_blended", "weld", ""),
    ("weld_face_concave", "weld", ""),
    ("weld_face_convex", "weld", ""),
    ("weld_face_flat", "weld", ""),
    ("weld_flag_all_around", "weld", ""),
    ("weld_flag_field", "weld", ""),
    ("weld_flag_tack", "weld", ""),
    ("weld_flip_side", "weld", ""),
    ("weld_folder", "weld", ""),
    ("weld_folder_tack", "weld", ""),
    ("weld_groove_bevel", "weld", ""),
    ("weld_groove_hy", "weld", ""),
    ("weld_groove_j", "weld", ""),
    ("weld_groove_k", "weld", ""),
    ("weld_groove_square", "weld", ""),
    ("weld_groove_u", "weld", ""),
    ("weld_groove_v", "weld", ""),
    ("weld_groove_x", "weld", ""),
    ("weld_groove_y", "weld", ""),
    ("weld_new_bead", "weld", ""),
    ("weld_show_passes", "weld", ""),
    ("weld_show_penetration", "weld", ""),
    ("weld_show_section", "weld", ""),
    ("weld_state_clash", "weld", ""),
    ("weld_state_lost_reference", "weld", ""),
    ("weld_state_no_mass", "weld", ""),
    ("weld_state_tight", "weld", ""),
    ("weld_symbol", "weld", ""),
    ("weld_tangent_chain", "weld", ""),
    ("weld_tint_concave", "weld", ""),
    ("weld_type_bead_line", "weld", ""),
    ("weld_type_cold_pressure", "weld", ""),
    ("weld_type_diffusion", "weld", ""),
    ("weld_type_edge", "weld", ""),
    ("weld_type_explosion", "weld", ""),
    ("weld_type_fillet", "weld", ""),
    ("weld_type_flanged_butt", "weld", ""),
    ("weld_type_flanged_corner", "weld", ""),
    ("weld_type_friction", "weld", ""),
    ("weld_type_friction_stir", "weld", ""),
    ("weld_type_fusion_seam", "weld", ""),
    ("weld_type_fusion_spot", "weld", ""),
    ("weld_type_groove", "weld", ""),
    ("weld_type_groove_fillet", "weld", ""),
    ("weld_type_magnetic_pulse", "weld", ""),
    ("weld_type_overlay", "weld", ""),
    ("weld_type_plug_slot", "weld", ""),
    ("weld_type_projection", "weld", ""),
    ("weld_type_resistance_seam", "weld", ""),
    ("weld_type_root_gap", "weld", ""),
    ("weld_type_seam_only", "weld", ""),
    ("weld_type_sheet_rip", "weld", ""),
    ("weld_type_spot", "weld", ""),
    ("weld_type_stake", "weld", ""),
    ("weld_type_stud", "weld", ""),
    ("weld_type_ultrasonic", "weld", ""),
    ("window_here", "export", ""),
    ("window_other", "export", ""),
    ("ws_animate", "move", ""),
    ("ws_design", "box", ""),
    ("ws_drawing", "sketch", ""),
    ("ws_render", "view", ""),
    ("zebra", "measure", ""),
];

/// The look's colour roles, palettes and accents with the artwork of this crate, so that theme
/// files written for those roles keep working.
static ICON_SET: IconSet = IconSet::new(IconData { masters: MASTERS, aliases: ALIASES, ..solidcraft_look::icons::DATA });

fn draw_transport(p: &Painter, c: Pos2, what: &str, col: Color32) {
    let s = 4.5;
    match what {
        "first" => {
            p.line_segment([pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)], Stroke::new(1.5, col));
            p.add(egui::Shape::convex_polygon(vec![pos2(c.x - s + 2.0, c.y), pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)], col, Stroke::NONE));
        }
        "back" => {
            p.add(egui::Shape::convex_polygon(vec![pos2(c.x - s, c.y), pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)], col, Stroke::NONE));
        }
        "forward" | "play" => {
            p.add(egui::Shape::convex_polygon(vec![pos2(c.x + s, c.y), pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)], col, Stroke::NONE));
        }
        "pause" => {
            p.rect_filled(Rect::from_center_size(pos2(c.x - 2.5, c.y), vec2(2.2, s * 2.0)), 0.5, col);
            p.rect_filled(Rect::from_center_size(pos2(c.x + 2.5, c.y), vec2(2.2, s * 2.0)), 0.5, col);
        }
        _ => {
            p.line_segment([pos2(c.x + s, c.y - s), pos2(c.x + s, c.y + s)], Stroke::new(1.5, col));
            p.add(egui::Shape::convex_polygon(vec![pos2(c.x + s - 2.0, c.y), pos2(c.x - s, c.y - s), pos2(c.x - s, c.y + s)], col, Stroke::NONE));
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

fn draw_axis_tip(p: &Painter, center: Pos2, name: &str, dir: [f64; 3], tip: Pos2, depth: f64, hovered: bool, t: Tokens, scale: f32) {
    let col = if dir[0] != 0.0 {
        t.axis_x
    } else if dir[1] != 0.0 {
        t.axis_y
    } else {
        t.axis_z
    };
    let positive = !name.starts_with('-');
    let r = if positive { (9.5 * scale).max(6.0) } else { (7.5 * scale).max(5.5) };
    let delta = tip - center;
    let dist = delta.length();
    if dist > r {
        let dir_2d = delta / dist;
        let end = tip - dir_2d * r;
        let line_w = if positive { 2.4 * scale } else { 1.6 * scale };
        let line_col = if positive {
            if depth < -0.05 { col.gamma_multiply(0.65) } else { col }
        } else {
            col.gamma_multiply(if depth < -0.05 { 0.45 } else { 0.65 })
        };
        p.line_segment([center, end], Stroke::new(line_w, line_col));
    }
    let lum = 0.299 * f32::from(col.r()) + 0.587 * f32::from(col.g()) + 0.114 * f32::from(col.b());
    let on_col = if lum > 150.0 { Color32::from_rgb(0x18, 0x1A, 0x1E) } else { Color32::WHITE };
    let label = name.to_uppercase();
    if positive {
        let fill = if depth < -0.05 && !hovered { col.gamma_multiply(0.75) } else { col };
        let stroke = if hovered {
            Stroke::new(1.8 * scale, t.text)
        } else {
            Stroke::new(1.0 * scale, t.border.gamma_multiply(0.6))
        };
        p.circle(tip, r, fill, stroke);
        p.text(tip, egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(10.5 * scale), on_col);
    } else {
        let fill = if hovered { col } else { t.panel.gamma_multiply(0.92) };
        let stroke = if hovered {
            Stroke::new(1.8 * scale, t.text)
        } else {
            Stroke::new(1.5 * scale, col.gamma_multiply(if depth < -0.05 { 0.65 } else { 0.9 }))
        };
        let txt_col = if hovered { on_col } else { col };
        p.circle(tip, r, fill, stroke);
        p.text(tip, egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(9.0 * scale), txt_col);
    }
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
    axis_radius: 12.0,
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

/// Registers an additional SVG icon in the embedded icon set so host widgets can reference it by
/// name. Installs the embedded icon set first if needed.
pub fn register_host_icon(name: &str, svg: &str) -> Result<(), String> {
    install_embed_look();
    // Host icons are line drawings in neutral source colours: draw them in the line role.
    ICON_SET.add(name, &svg.replace("#93c5fd", "none").replace("#111111", "currentColor"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_master_parses_and_every_alias_names_one() {
        for (name, _, source) in MASTERS {
            assert!(ICON_SET.parse(source).is_ok(), "{name}: {:?}", ICON_SET.parse(source).err());
        }
        for (alias, master, _) in ICON_SET.data().aliases {
            assert!(MASTERS.iter().any(|(name, ..)| name == master), "{alias} -> {master}");
        }
    }
}
