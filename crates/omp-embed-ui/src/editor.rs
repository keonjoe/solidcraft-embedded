//! Thin host wrapper around SolidCraft's native `SolveApp` in `embed_editor` mode.
//!
//! Disables SolidCraft's application bar, start page, file shortcuts, updater, usage statistics,
//! agent chat, and community links: the host owns the application shell, files, fonts and style,
//! while SolidCraft owns 3D sketching, constraints, features, assemblies, and STEP.

use serde_json::{Value, json};
use solidcraft_engine::Session;
use solidcraft_ui_egui::{HostSecondarySwitcher, HostWorkspace, Services, SolveApp};
use std::sync::Arc;

use solidcraft_embed::host::{
    BodyTessSi, ComponentSummary, FeatureSummary, JointSummarySi, ParamSummary, SketchAreaSi, SolidCraftHost,
};

/// Current selection snapshot read from the embedded SolidCraft editor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedSelection {
    /// Selected body names (in world coordinates).
    pub bodies: Vec<String>,
    /// Selected faces as `(body_name, persistent_face_name)` pairs.
    pub faces: Vec<(String, String)>,
    /// Selected edges as `(body_name, edge_index)` pairs.
    pub edges: Vec<(String, usize)>,
    /// Selected timeline feature IDs.
    pub features: Vec<u64>,
}

/// Embedded `SolveApp` editor owned by a document of the host.
pub struct EmbeddedCadEditor {
    pub app: SolveApp,
    wgpu_bound: bool,
    /// The theme file that the host gave last.
    theme: String,
    /// SolidCraft's own egui styles (dark, light), in the context only while the editor draws.
    styles: Option<[Arc<egui::Style>; 2]>,
    /// The design as of `revision`. Holding it makes any write copy it, so the same pointer means the same design.
    last_doc: Arc<solidcraft_doc::Document>,
    /// `last_doc` as JSON, to tell a write that changed nothing.
    last_json: String,
    revision: u64,
}

impl EmbeddedCadEditor {
    /// Create a new embedded SolidCraft editor with a blank document.
    pub fn new(render_state: Option<&egui_wgpu::RenderState>) -> Self {
        solidcraft_engine_app::install();
        crate::icons::install_embed_look();
        solidcraft_look::install_tables();
        let session = solidcraft_engine_app::session();
        Self::from_session(session, render_state)
    }

    /// Create an embedded editor from an existing SolidCraft design JSON string.
    pub fn from_design_json(
        design_json: &str,
        render_state: Option<&egui_wgpu::RenderState>,
    ) -> Result<Self, String> {
        solidcraft_engine_app::install();
        crate::icons::install_embed_look();
        solidcraft_look::install_tables();
        let doc: solidcraft_doc::Document =
            serde_json::from_str(design_json).map_err(|e| format!("parse SolidCraft design: {e}"))?;
        let mut session = solidcraft_engine_app::session_new(doc);
        session.model.evaluate(&session.doc);
        Ok(Self::from_session(session, render_state))
    }

    fn from_session(session: Session, render_state: Option<&egui_wgpu::RenderState>) -> Self {
        let mut app = SolveApp::new(session, Services::default());
        configure_embedded_app(&mut app);
        // Middle drag orbits, with Shift it pans and with Ctrl it zooms; right drag pans, as in the
        // host's other 3D views.
        app.preferences.nav = "creo".to_owned();
        app.preferences.middle_double_click = "fit".to_owned();
        app.preferences.nav_button_map.insert("right".to_owned(), "pan".to_owned());
        let wgpu_bound = if let Some(rs) = render_state {
            app.set_wgpu_split(rs, 24, 0, 4);
            true
        } else {
            app.gpu_unavailable();
            false
        };
        let last_doc = Arc::clone(&app.session.doc);
        let last_json = design_json(&last_doc).unwrap_or_default();
        Self {
            app,
            wgpu_bound,
            theme: String::new(),
            styles: None,
            last_doc,
            last_json,
            revision: 1,
        }
    }

    /// Bind `wgpu` rendering once `eframe`'s `RenderState` is available (no-op if already bound).
    pub fn ensure_wgpu(&mut self, render_state: Option<&egui_wgpu::RenderState>) {
        if !self.wgpu_bound {
            if let Some(rs) = render_state {
                self.app.set_wgpu_split(rs, 24, 0, 4);
                self.wgpu_bound = true;
            }
        }
    }

    /// Whether the embedded editor is currently backed by a live `wgpu` viewport.
    pub fn has_wgpu(&self) -> bool {
        self.wgpu_bound
    }

    /// Replace the active document from SolidCraft JSON.
    pub fn load_design_json(&mut self, design_json: &str) -> Result<(), String> {
        let doc: solidcraft_doc::Document =
            serde_json::from_str(design_json).map_err(|e| format!("parse SolidCraft design: {e}"))?;
        self.replace_document(doc);
        Ok(())
    }

    /// Reset to a fresh empty SolidCraft document.
    pub fn load_empty(&mut self) {
        self.replace_document(solidcraft_doc::Document::default());
    }

    /// Replace the active document directly.
    pub fn replace_document(&mut self, doc: solidcraft_doc::Document) {
        let mut session = solidcraft_engine_app::session_new(doc);
        session.model.evaluate(&session.doc);
        self.app.session = session;
        self.app.home.open = false;
        let _ = self.app.run("view.fit", json!({}));
        self.last_doc = Arc::clone(&self.app.session.doc);
        self.last_json = design_json(&self.last_doc).unwrap_or_default();
        self.revision = self.revision.wrapping_add(1);
    }

    /// Serialize the live SolidCraft document to JSON for host storage.
    pub fn to_design_json(&self) -> Result<String, String> {
        if Arc::ptr_eq(&self.last_doc, &self.app.session.doc) && !self.last_json.is_empty() {
            return Ok(self.last_json.clone());
        }
        design_json(&self.app.session.doc)
    }

    /// Monotonic revision counter bumped whenever the document changes in the embedded editor.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Draws the editor in the colours of the theme file `json` (`solidcraft-theme/1`), so that it
    /// matches the host. Cheap when `json` is the theme it has already.
    pub fn set_theme(&mut self, json: &str) -> Result<(), String> {
        if self.theme == json {
            return Ok(());
        }
        let mut theme = solidcraft_ui_kit::theme_files::parse(json)?;
        theme.id = "host".to_owned();
        self.app.ui.dark = theme.base.is_dark();
        self.app.preferences.theme.clone_from(&theme.id);
        self.app.preferences.custom_themes = vec![theme];
        self.theme = json.to_owned();
        Ok(())
    }

    /// Configures host-provided workspaces shown alongside Design in the workspace switcher menu.
    pub fn set_host_workspaces(&mut self, workspaces: Vec<HostWorkspace>) {
        self.app.host_workspaces = workspaces;
    }

    /// Takes any pending host workspace switch requested from the workspace switcher menu.
    pub fn take_host_workspace_request(&mut self) -> Option<String> {
        self.app.take_host_workspace_request()
    }

    /// Configures an optional host secondary dropdown switcher rendered beside the Workspace switcher.
    pub fn set_host_secondary_switcher(&mut self, switcher: Option<HostSecondarySwitcher>) {
        self.app.host_secondary_switcher = switcher;
    }

    /// Takes the anchor rect if the host secondary switcher was clicked this frame.
    pub fn take_host_secondary_switcher_click(&mut self) -> Option<egui::Rect> {
        self.app.take_host_secondary_switcher_click()
    }

    /// Render the full embedded SolidCraft editor (ribbon, browser, timeline, 3D viewport, dialogs)
    /// inside `ui`. Returns `true` if the document changed during this frame. The host's egui style
    /// and zoom stay as they are.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        self.ui_with_sub_ribbon(ui, 0.0, |_| {})
    }

    /// Render the full embedded SolidCraft editor inside `ui`, inserting a host-drawn strip of
    /// `sub_ribbon_height` directly underneath SolidCraft's main CAD ribbon and above the Browser,
    /// Timeline, and 3D viewport overlays. The host's egui style is active while `draw_sub_ribbon`
    /// runs so host controls match the surrounding application chrome.
    pub fn ui_with_sub_ribbon(
        &mut self,
        ui: &mut egui::Ui,
        sub_ribbon_height: f32,
        draw_sub_ribbon: impl FnOnce(&mut egui::Ui),
    ) -> bool {
        let ctx = ui.ctx().clone();
        configure_embedded_app(&mut self.app);
        self.app.preferences.ui_scale = ctx.zoom_factor();
        let themes = [egui::Theme::Dark, egui::Theme::Light];
        let host_styles = themes.map(|t| ctx.style_of(t));
        let host_style = Arc::clone(ui.style());
        if let Some(own) = &self.styles {
            for (theme, style) in themes.into_iter().zip(own) {
                ctx.set_style_of(theme, Arc::clone(style));
            }
        }
        self.app.logic(&ctx);
        ui.set_style(ctx.global_style());
        solidcraft_ui_egui::view_windows::prepare(&mut self.app, &ctx);
        if sub_ribbon_height > 0.0 {
            let mut draw = Some(draw_sub_ribbon);
            self.app.ui_with_sub_ribbon(ui, sub_ribbon_height, |ui| {
                let sc_styles = themes.map(|t| ctx.style_of(t));
                let sc_style = Arc::clone(ui.style());
                for (theme, style) in themes.into_iter().zip(&host_styles) {
                    ctx.set_style_of(theme, Arc::clone(style));
                }
                ui.set_style(Arc::clone(&host_style));
                if let Some(f) = draw.take() {
                    f(ui);
                }
                for (theme, style) in themes.into_iter().zip(sc_styles) {
                    ctx.set_style_of(theme, style);
                }
                ui.set_style(sc_style);
            });
        } else {
            self.app.ui(ui);
        }
        self.styles = Some(themes.map(|t| ctx.style_of(t)));
        for (theme, style) in themes.into_iter().zip(host_styles) {
            ctx.set_style_of(theme, style);
        }
        ui.set_style(host_style);
        self.note_change()
    }

    /// Counts a changed design as a new revision. Returns whether it changed.
    fn note_change(&mut self) -> bool {
        if Arc::ptr_eq(&self.last_doc, &self.app.session.doc) {
            return false;
        }
        self.last_doc = Arc::clone(&self.app.session.doc);
        let json = design_json(&self.last_doc).unwrap_or_default();
        if json == self.last_json {
            return false;
        }
        self.last_json = json;
        self.revision = self.revision.wrapping_add(1);
        true
    }

    /// Whether the editor has a step to undo.
    pub fn can_undo(&self) -> bool {
        !self.app.session.undo.is_empty()
    }

    /// Whether the editor has a step to redo.
    pub fn can_redo(&self) -> bool {
        !self.app.session.redo.is_empty()
    }

    /// Whether a sketch, a tool or a dialog is open in the editor.
    pub fn is_editing(&self) -> bool {
        self.app.session.active_sketch.is_some() || self.app.tool.is_some() || self.app.dialog.is_some()
    }

    /// Takes back the last step of the design, or of the sketch that is being edited.
    pub fn undo(&mut self) {
        let _ = self.app.run("edit.undo", json!({}));
    }

    /// Repeats the step that was taken back last.
    pub fn redo(&mut self) {
        let _ = self.app.run("edit.redo", json!({}));
    }

    /// Release GPU viewport textures for views no longer displayed.
    pub fn retain_view_pictures(&mut self, state: Option<&egui_wgpu::RenderState>) {
        self.app.retain_view_pictures(state);
    }

    /// Execute a SolidCraft command through the embedded editor (keeps UI state & undo history in sync).
    pub fn execute(&mut self, cmd: &str, params: Value) -> Result<Value, String> {
        let res = self.app.run(cmd, params);
        self.note_change();
        res
    }

    /// Current user selection inside the embedded editor, mapped to persistent face names where available.
    pub fn selection(&self) -> EmbeddedSelection {
        let mut out = EmbeddedSelection::default();
        let state = self.app.session.world_state().unwrap_or_else(|_| self.app.session.model.state());
        for sel in self.app.highlighted() {
            match sel {
                solidcraft_engine::Sel::Body { name } => {
                    if !out.bodies.contains(&name) {
                        out.bodies.push(name);
                    }
                }
                solidcraft_engine::Sel::Face { body, index, .. } => {
                    let persistent = state
                        .bodies
                        .iter()
                        .find(|b| b.name == body)
                        .and_then(|b| solidcraft_doc::naming::face_names(b).get(index).cloned())
                        .unwrap_or_else(|| format!("face:{index}"));
                    let entry = (body, persistent);
                    if !out.faces.contains(&entry) {
                        out.faces.push(entry);
                    }
                }
                solidcraft_engine::Sel::Edge { body, index, .. } => {
                    let entry = (body, index);
                    if !out.edges.contains(&entry) {
                        out.edges.push(entry);
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Extract evaluated bodies in SI units directly from the live embedded editor session.
    pub fn bodies_si(&mut self) -> Vec<BodyTessSi> {
        solidcraft_embed::host::bodies_si_from_session(&mut self.app.session)
    }

    /// Extract assembly joints in SI units directly from the live embedded editor session.
    pub fn joints_si(&self) -> Vec<JointSummarySi> {
        solidcraft_embed::assembly::joints_si(&self.app.session)
    }

    /// Extract user parameters in SI units directly from the live embedded editor session.
    pub fn parameters(&self) -> Vec<ParamSummary> {
        solidcraft_embed::host::parameters_from_session(&self.app.session)
    }

    /// The material areas of the sketches that close at least one region (metres).
    pub fn sketch_areas_si(&mut self) -> Vec<SketchAreaSi> {
        solidcraft_embed::host::sketch_areas_si_from_session(&mut self.app.session)
    }

    /// Extract timeline feature summaries.
    pub fn features(&self) -> Vec<FeatureSummary> {
        solidcraft_embed::host::features_from_session(&self.app.session)
    }

    /// Extract assembly component summaries.
    pub fn components(&self) -> Vec<ComponentSummary> {
        solidcraft_embed::host::components_from_session(&self.app.session)
    }

    /// Build a temporary headless [`SolidCraftHost`] clone of the current document for export/conversion.
    pub fn snapshot_host(&self) -> Result<SolidCraftHost, String> {
        let json = self.to_design_json()?;
        SolidCraftHost::from_design_json(&json)
    }
}

fn configure_embedded_app(app: &mut SolveApp) {
    app.embed_editor = true;
    app.host_fonts = true;
    // The host has its own command search, and its own "Model" tab above this ribbon.
    app.host_hides_search = true;
    app.host_tab_names = vec![("MODEL".to_owned(), "Solid".to_owned())];
    app.custom_titlebar = false;
    app.home.open = false;
    app.preferences.ai_features = false;
    app.preferences.ai_toolbar_button = false;
    app.preferences.agent_control = false;
    app.preferences.connect_ai_apps = false;
    app.preferences.show_donate_button = false;
    app.preferences.show_discord_button = false;
    app.preferences.check_updates = false;
}

fn design_json(doc: &solidcraft_doc::Document) -> Result<String, String> {
    serde_json::to_string_pretty(doc).map_err(|e| format!("serialize SolidCraft design: {e}"))
}
