// Copyright (c) 2026 Tymofii Kosovskyi
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! The dock: which panels exist, how they are arranged by default, and where
//! the user's own arrangement is kept between runs.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::base::dock::{PanelId, PanelView};
use gpui_kit::component::dock::{DockAreaState, DockLayout, PanelInfo, PanelState, panel_handle, register_panel};
use gpui_kit::*;

use crate::assets::AppIcon;
use crate::bookmarks::BookmarksView;
use crate::skin::SavedStrip;
use crate::console::ConsoleView;
use crate::decompiler::DecompilerView;
use crate::disassembly::DisassemblyView;
use crate::functions::FunctionList;
use crate::graph::GraphView;
use crate::linear::LinearView;
use crate::scanner::ScannerView;
use crate::search::SearchView;
use crate::triage::TriageView;
use crate::hex::HexView;
use crate::strings::StringsView;
use crate::types::TypesView;
use crate::variables::VariablesView;
use crate::xrefs::XrefsView;

/// Every panel the dock can hold. The one place a panel's saved name and title
/// are written down; menus, the registry and the default layout all read them
/// from here. None is special: any of them can be closed and opened again,
/// and its view, with what it holds, outlives its tab (see [`Views`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelKind {
    Functions,
    Decompiler,
    Disassembly,
    Graph,
    Linear,
    Xrefs,
    Triage,
    Bookmarks,
    Types,
    Find,
    Console,
    Scanner,
    Variables,
    Hex,
    Strings,
}

impl PanelKind {
    pub const ALL: [PanelKind; 15] = [
        Self::Functions,
        Self::Decompiler,
        Self::Disassembly,
        Self::Graph,
        Self::Linear,
        Self::Xrefs,
        Self::Triage,
        Self::Bookmarks,
        Self::Types,
        Self::Find,
        Self::Console,
        Self::Scanner,
        Self::Variables,
        Self::Hex,
        Self::Strings,
    ];

    /// The name a saved layout knows the panel by. Once chosen, never change
    /// it: a renamed panel is one the saved layout no longer finds.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Functions => "functions",
            Self::Decompiler => "decompiler",
            Self::Disassembly => "disassembly",
            Self::Graph => "graph",
            Self::Linear => "linear",
            Self::Xrefs => "xrefs",
            Self::Triage => "triage",
            Self::Bookmarks => "bookmarks",
            Self::Types => "types",
            Self::Find => "find",
            Self::Console => "console",
            Self::Scanner => "scanner",
            Self::Variables => "variables",
            Self::Hex => "hex",
            Self::Strings => "strings",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Functions => "Functions",
            Self::Decompiler => "Decompiler",
            Self::Disassembly => "Disassembly",
            Self::Graph => "Graph",
            Self::Linear => "Linear",
            Self::Xrefs => "Cross-references",
            Self::Triage => "Triage",
            Self::Bookmarks => "Bookmarks",
            Self::Types => "Types",
            Self::Find => "Find",
            Self::Console => "Console",
            Self::Scanner => "Memory scanner",
            Self::Variables => "Variables",
            Self::Hex => "Hex",
            Self::Strings => "Strings",
        }
    }

    /// The icon the Tauri build gave this widget, from the same set.
    pub const fn icon(self) -> AppIcon {
        match self {
            Self::Functions => AppIcon::Strings,
            Self::Decompiler => AppIcon::Decomp,
            Self::Disassembly => AppIcon::Disasm,
            Self::Graph => AppIcon::Graph,
            Self::Linear => AppIcon::Disasm,
            Self::Xrefs => AppIcon::Xref,
            Self::Triage => AppIcon::Chip,
            Self::Bookmarks => AppIcon::Bookmark,
            Self::Types => AppIcon::Type,
            Self::Find => AppIcon::Search,
            Self::Console => AppIcon::Term,
            Self::Scanner => AppIcon::Scan,
            Self::Variables => AppIcon::Scope,
            Self::Hex => AppIcon::Hex,
            Self::Strings => AppIcon::Strings,
        }
    }

    /// The panel whose tab group this one joins when it is opened again; `None`
    /// opens it as a column of its own on the left.
    pub const fn companion(self) -> Option<PanelKind> {
        match self {
            Self::Functions => None,
            Self::Decompiler | Self::Graph | Self::Linear => Some(Self::Decompiler),
            Self::Xrefs | Self::Bookmarks | Self::Find | Self::Variables | Self::Strings => Some(Self::Xrefs),
            Self::Disassembly | Self::Console | Self::Triage | Self::Types | Self::Scanner | Self::Hex => Some(Self::Disassembly),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// Show a panel: select its tab where the dock holds it, add it where it does not.
#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(namespace = n0xis, no_json)]
pub struct ShowPanel(pub SharedString);

/// The dock area's id, and the version of the default arrangement. Bump the
/// version when the default changes in a way an old saved layout should not
/// survive; a saved layout of another version is set aside, and the user told.
pub const AREA_ID: &str = "n0xis-main";
pub const LAYOUT_VERSION: usize = 2;

/// The one instance of each view. A restored layout names panels; the builders
/// registered below return these instances rather than new ones, so what a
/// view holds (the function list, the open decompilation) survives a reload.
#[derive(Clone)]
pub struct Views {
    pub functions: Entity<FunctionList>,
    pub decompiler: Entity<DecompilerView>,
    pub disassembly: Entity<DisassemblyView>,
    pub graph: Entity<GraphView>,
    pub linear: Entity<LinearView>,
    pub xrefs: Entity<XrefsView>,
    pub triage: Entity<TriageView>,
    pub bookmarks: Entity<BookmarksView>,
    pub types: Entity<TypesView>,
    pub find: Entity<SearchView>,
    pub console: Entity<ConsoleView>,
    pub scanner: Entity<ScannerView>,
    pub variables: Entity<VariablesView>,
    pub hex: Entity<HexView>,
    pub strings: Entity<StringsView>,
}

impl Global for Views {}

impl Views {
    pub fn handle(&self, kind: PanelKind) -> Arc<dyn PanelView> {
        match kind {
            PanelKind::Functions => panel_handle(self.functions.clone()),
            PanelKind::Decompiler => panel_handle(self.decompiler.clone()),
            PanelKind::Disassembly => panel_handle(self.disassembly.clone()),
            PanelKind::Graph => panel_handle(self.graph.clone()),
            PanelKind::Linear => panel_handle(self.linear.clone()),
            PanelKind::Xrefs => panel_handle(self.xrefs.clone()),
            PanelKind::Triage => panel_handle(self.triage.clone()),
            PanelKind::Bookmarks => panel_handle(self.bookmarks.clone()),
            PanelKind::Types => panel_handle(self.types.clone()),
            PanelKind::Find => panel_handle(self.find.clone()),
            PanelKind::Console => panel_handle(self.console.clone()),
            PanelKind::Scanner => panel_handle(self.scanner.clone()),
            PanelKind::Variables => panel_handle(self.variables.clone()),
            PanelKind::Hex => panel_handle(self.hex.clone()),
            PanelKind::Strings => panel_handle(self.strings.clone()),
        }
    }

    /// Take `kind` out of the dock. Its view stays, with what it holds, and
    /// comes back with it when the panel is shown again.
    pub fn remove_from(&self, kind: PanelKind, area: &mut gpui_kit::base::dock::DockArea, window: &mut Window, cx: &mut Context<gpui_kit::base::dock::DockArea>) {
        match kind {
            PanelKind::Functions => area.remove_panel(self.functions.clone(), window, cx),
            PanelKind::Decompiler => area.remove_panel(self.decompiler.clone(), window, cx),
            PanelKind::Disassembly => area.remove_panel(self.disassembly.clone(), window, cx),
            PanelKind::Graph => area.remove_panel(self.graph.clone(), window, cx),
            PanelKind::Linear => area.remove_panel(self.linear.clone(), window, cx),
            PanelKind::Xrefs => area.remove_panel(self.xrefs.clone(), window, cx),
            PanelKind::Triage => area.remove_panel(self.triage.clone(), window, cx),
            PanelKind::Bookmarks => area.remove_panel(self.bookmarks.clone(), window, cx),
            PanelKind::Types => area.remove_panel(self.types.clone(), window, cx),
            PanelKind::Find => area.remove_panel(self.find.clone(), window, cx),
            PanelKind::Console => area.remove_panel(self.console.clone(), window, cx),
            PanelKind::Scanner => area.remove_panel(self.scanner.clone(), window, cx),
            PanelKind::Variables => area.remove_panel(self.variables.clone(), window, cx),
            PanelKind::Hex => area.remove_panel(self.hex.clone(), window, cx),
            PanelKind::Strings => area.remove_panel(self.strings.clone(), window, cx),
        }
    }

    /// The id the dock knows a panel by.
    pub fn panel_id(&self, kind: PanelKind) -> PanelId {
        let entity = match kind {
            PanelKind::Functions => self.functions.entity_id(),
            PanelKind::Decompiler => self.decompiler.entity_id(),
            PanelKind::Disassembly => self.disassembly.entity_id(),
            PanelKind::Graph => self.graph.entity_id(),
            PanelKind::Linear => self.linear.entity_id(),
            PanelKind::Xrefs => self.xrefs.entity_id(),
            PanelKind::Triage => self.triage.entity_id(),
            PanelKind::Bookmarks => self.bookmarks.entity_id(),
            PanelKind::Types => self.types.entity_id(),
            PanelKind::Find => self.find.entity_id(),
            PanelKind::Console => self.console.entity_id(),
            PanelKind::Scanner => self.scanner.entity_id(),
            PanelKind::Variables => self.variables.entity_id(),
            PanelKind::Hex => self.hex.entity_id(),
            PanelKind::Strings => self.strings.entity_id(),
        };
        PanelId::from(entity)
    }
}

/// Tell the dock how to rebuild each panel a saved layout names. The builders
/// read [`Views`], which the workbench sets before any layout is loaded.
pub fn register_panels(cx: &mut App) {
    for kind in PanelKind::ALL {
        register_panel(cx, kind.name(), move |_, _, cx| cx.global::<Views>().handle(kind));
    }
}

fn tabs(views: &Views, kinds: &[PanelKind], cx: &App) -> DockLayout {
    kinds.iter().fold(DockLayout::tabs(), |tabs, &kind| tabs.panel_view(views.handle(kind), cx))
}

/// Put another panel where `instead_of` is, in its group, and take
/// `instead_of` out of the dock (its view, and what it holds, stays).
#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(namespace = n0xis, no_json)]
pub struct ReplacePanel {
    pub with: SharedString,
    pub instead_of: SharedString,
}

/// Switch to a workspace, by its saved name.
#[derive(Clone, PartialEq, serde::Deserialize, Action)]
#[action(namespace = n0xis, no_json)]
pub struct SwitchWorkspace(pub SharedString);

/// A named arrangement of panels. Each keeps its own layout and its own undo
/// history; the panels themselves are shared, so a view and what it holds is
/// the same in every workspace that shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Workspace {
    Decompile,
    Static,
    Graph,
    Dynamic,
}

impl Workspace {
    pub const ALL: [Workspace; 4] = [Self::Decompile, Self::Static, Self::Graph, Self::Dynamic];

    /// The name saved files and actions know it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Decompile => "decompile",
            Self::Static => "static",
            Self::Graph => "graph",
            Self::Dynamic => "dynamic",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.name() == name)
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Decompile => "Decompile",
            Self::Static => "Static",
            Self::Graph => "Graph",
            Self::Dynamic => "Dynamic",
        }
    }

    /// The arrangement a workspace starts with, and goes back to on Reset Layout.
    pub fn default_layout(self, views: &Views, cx: &App) -> DockLayout {
        use PanelKind::*;
        match self {
            Self::Decompile => default_layout(views, cx),
            // The image first: its headers and types beside the code, search
            // and references below.
            Self::Static => DockLayout::h_split()
                .child(tabs(views, &[Functions], cx), Some(px(300.)))
                .child(
                    DockLayout::v_split()
                        .child(
                            DockLayout::h_split()
                                .child(tabs(views, &[Decompiler, Linear], cx), None)
                                .child(tabs(views, &[Triage, Types, Variables], cx), Some(px(430.))),
                            None,
                        )
                        .child(
                            DockLayout::h_split()
                                .child(tabs(views, &[Disassembly, Hex], cx), None)
                                .child(tabs(views, &[Strings, Find, Xrefs, Bookmarks], cx), Some(px(430.))),
                            Some(px(300.)),
                        ),
                    None,
                ),
            // One function's graph, with the list to pick it from.
            Self::Graph => DockLayout::h_split()
                .child(tabs(views, &[Functions], cx), Some(px(260.)))
                .child(tabs(views, &[Graph], cx), None),
            // A running process: the scanner, and the console for anything else.
            Self::Dynamic => DockLayout::v_split()
                .child(tabs(views, &[Scanner], cx), None)
                .child(tabs(views, &[Console], cx), Some(px(240.))),
        }
    }
}

/// Functions on the left; the code views in the middle over the disassembly,
/// the bytes and the console; references, variables, bookmarks and search on
/// the right.
pub fn default_layout(views: &Views, cx: &App) -> DockLayout {
    use PanelKind::*;
    DockLayout::h_split()
        .child(tabs(views, &[Functions], cx), Some(px(300.)))
        .child(
            DockLayout::v_split()
                .child(
                    DockLayout::h_split()
                        .child(tabs(views, &[Decompiler, Graph, Linear], cx), None)
                        .child(tabs(views, &[Xrefs, Variables, Bookmarks, Find], cx), Some(px(430.))),
                    None,
                )
                .child(tabs(views, &[Disassembly, Hex, Console, Triage, Types], cx), Some(px(280.))),
            None,
        )
}

/// `ui-layout.json` in the GUI's config directory.
pub fn layout_file() -> Option<PathBuf> {
    crate::config::dir().map(|dir| dir.join("ui-layout.json"))
}

/// Why a saved layout was not used. Saying so matters: a layout that silently
/// snaps back to the default looks like the app forgot what the user did.
#[derive(Debug, PartialEq)]
pub enum SavedLayout {
    Missing,
    Unreadable(String),
    OtherVersion(Option<usize>),
}

impl SavedLayout {
    /// A sentence for the user, or nothing when there was simply no saved layout.
    pub fn explain(&self) -> Option<String> {
        match self {
            Self::Missing => None,
            Self::Unreadable(e) => Some(format!("The saved panel layout could not be read ({e}); using the default.")),
            Self::OtherVersion(v) => Some(format!(
                "The saved panel layout is from another version ({}); using the default.",
                v.map_or_else(|| "none".to_string(), |v| v.to_string())
            )),
        }
    }
}

/// A workspace as it was left: the dock's own layout, and where each group's
/// tabs run, which the dock does not know about.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrangement {
    pub dock: DockAreaState,
    pub strips: Vec<SavedStrip>,
}

impl Arrangement {
    /// A layout whose groups all have their tabs along the top.
    pub fn plain(dock: DockAreaState) -> Self {
        Self { dock, strips: Vec::new() }
    }
}

/// What `ui-layout.json` holds: the layout of each workspace that has one,
/// and the workspace in use.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SavedWorkspaces {
    pub workspaces_version: u32,
    pub current: Workspace,
    pub layouts: BTreeMap<Workspace, DockAreaState>,
    /// Each workspace's groups whose tabs do not run along the top. A file
    /// written before tabs could go elsewhere has none, and reads as such.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub strips: BTreeMap<Workspace, Vec<SavedStrip>>,
}

/// The shape of [`SavedWorkspaces`].
const WORKSPACES_VERSION: u32 = 1;

impl SavedWorkspaces {
    pub fn new(current: Workspace, arrangements: BTreeMap<Workspace, Arrangement>) -> Self {
        let mut layouts = BTreeMap::new();
        let mut strips = BTreeMap::new();
        for (workspace, arrangement) in arrangements {
            if !arrangement.strips.is_empty() {
                strips.insert(workspace, arrangement.strips);
            }
            layouts.insert(workspace, arrangement.dock);
        }
        Self { workspaces_version: WORKSPACES_VERSION, current, layouts, strips }
    }

    /// Each workspace's layout with its strips.
    pub fn arrangements(mut self) -> BTreeMap<Workspace, Arrangement> {
        self.layouts
            .into_iter()
            .map(|(workspace, dock)| (workspace, Arrangement { dock, strips: self.strips.remove(&workspace).unwrap_or_default() }))
            .collect()
    }
}

/// `state` without the panels this build does not have, and without the groups
/// that held nothing else; nothing at all when none is left. The dock would
/// draw such a panel as a tab that says it is not registered. `gone` collects
/// their names.
fn known_panels(mut state: PanelState, gone: &mut Vec<String>) -> Option<PanelState> {
    let had = state.children.len();
    if let PanelInfo::Panel(_) = state.info {
        if PanelKind::from_name(&state.panel_name).is_none() {
            gone.push(state.panel_name);
            return None;
        }
        return Some(state);
    }
    let kept: Vec<Option<PanelState>> = state.children.into_iter().map(|child| known_panels(child, gone)).collect();
    match &mut state.info {
        // The same panel stays shown; where it is the one gone, the next one is.
        PanelInfo::Tabs { active_index } if kept.iter().any(Option::is_none) => {
            let before = kept.iter().take(*active_index).flatten().count();
            *active_index = before.min(kept.iter().flatten().count().saturating_sub(1));
        }
        PanelInfo::Stack { sizes, .. } if sizes.len() == had => {
            let mut stays = kept.iter().map(Option::is_some);
            sizes.retain(|_| stays.next().unwrap_or(true));
        }
        _ => {}
    }
    state.children = kept.into_iter().flatten().collect();
    (had == 0 || !state.children.is_empty()).then_some(state)
}

/// Take the panels this build does not have out of every saved workspace; one
/// left with none starts from its default. Returns what to tell the user.
fn drop_unknown_panels(saved: &mut SavedWorkspaces) -> Option<String> {
    let mut gone = Vec::new();
    for (workspace, mut dock) in std::mem::take(&mut saved.layouts) {
        match known_panels(dock.center, &mut gone) {
            Some(center) => {
                dock.center = center;
                saved.layouts.insert(workspace, dock);
            }
            None => {
                saved.strips.remove(&workspace);
            }
        }
    }
    // A group's strip is found by the names of its panels.
    for strip in saved.strips.values_mut().flatten() {
        strip.panels.retain(|name| PanelKind::from_name(name).is_some());
    }
    gone.sort_unstable();
    gone.dedup();
    (!gone.is_empty()).then(|| format!("The saved layout had panels this version does not have, so they were left out: {}.", gone.join(", ")))
}

/// Read the saved workspaces. A file from before workspaces (one layout) is
/// taken as the Decompile workspace's layout rather than set aside; a
/// workspace whose layout is of another version starts from its default, and
/// a panel this build does not have is left out. The second value says so.
pub fn read_workspaces_from(json: Option<&str>) -> Result<(SavedWorkspaces, Option<String>), SavedLayout> {
    let json = json.ok_or(SavedLayout::Missing)?;
    if let Ok(mut saved) = serde_json::from_str::<SavedWorkspaces>(json) {
        if saved.workspaces_version != WORKSPACES_VERSION {
            return Err(SavedLayout::OtherVersion(Some(saved.workspaces_version as usize)));
        }
        let stale: Vec<Workspace> = saved.layouts.iter().filter(|(_, s)| s.version != Some(LAYOUT_VERSION)).map(|(w, _)| *w).collect();
        for w in &stale {
            saved.layouts.remove(w);
            saved.strips.remove(w);
        }
        let stale_note = (!stale.is_empty()).then(|| {
            let names: Vec<&str> = stale.iter().map(|w| w.title()).collect();
            format!("The saved layout of {} is from another version; those start from their default.", names.join(", "))
        });
        let notes: Vec<String> = stale_note.into_iter().chain(drop_unknown_panels(&mut saved)).collect();
        return Ok((saved, (!notes.is_empty()).then(|| notes.join(" "))));
    }
    // One layout, as saved before there were workspaces.
    let single = read_saved_from(Some(json))?;
    let mut saved = SavedWorkspaces::new(Workspace::Decompile, BTreeMap::from([(Workspace::Decompile, Arrangement::plain(single))]));
    let note = drop_unknown_panels(&mut saved);
    Ok((saved, note))
}

pub fn read_workspaces() -> Result<(SavedWorkspaces, Option<String>), SavedLayout> {
    let path = layout_file().ok_or(SavedLayout::Missing)?;
    match std::fs::read_to_string(&path) {
        Ok(json) => read_workspaces_from(Some(&json)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(SavedLayout::Missing),
        Err(e) => Err(SavedLayout::Unreadable(e.to_string())),
    }
}

pub fn write_workspaces(saved: &SavedWorkspaces) -> std::io::Result<()> {
    let path = layout_file().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no config directory"))?;
    let json = serde_json::to_string_pretty(saved).map_err(std::io::Error::other)?;
    crate::config::write_atomic(&path, &json)
}

pub fn read_saved_from(json: Option<&str>) -> Result<DockAreaState, SavedLayout> {
    let json = json.ok_or(SavedLayout::Missing)?;
    let state: DockAreaState = serde_json::from_str(json).map_err(|e| SavedLayout::Unreadable(e.to_string()))?;
    if state.version != Some(LAYOUT_VERSION) {
        return Err(SavedLayout::OtherVersion(state.version));
    }
    Ok(state)
}


/// Layout changes, for undo and redo. Entries are whole arrangements, tabs'
/// sides included; identical neighbours are never stored, so loading a
/// snapshot (which reports a change) does not add a step.
#[derive(Default)]
pub struct History {
    past: Vec<Arrangement>,
    future: Vec<Arrangement>,
    current: Option<Arrangement>,
}

/// How many layout steps undo can go back.
pub const HISTORY_DEPTH: usize = 80;

impl History {
    /// Record the layout as it is now; a new edit forks history.
    pub fn record(&mut self, now: Arrangement) {
        if self.current.as_ref() == Some(&now) {
            return;
        }
        if let Some(previous) = self.current.replace(now) {
            self.past.push(previous);
            if self.past.len() > HISTORY_DEPTH {
                self.past.remove(0);
            }
        }
        self.future.clear();
    }

    /// After loading a snapshot, the dock's own account of what it now holds
    /// replaces the snapshot, so a load that normalizes the layout does not
    /// read as one more edit.
    pub fn replace_current(&mut self, now: Arrangement) {
        self.current = Some(now);
    }

    /// The layout to go back to, if any.
    pub fn undo(&mut self) -> Option<Arrangement> {
        let previous = self.past.pop()?;
        if let Some(current) = self.current.replace(previous.clone()) {
            self.future.push(current);
        }
        Some(previous)
    }

    /// The layout to go forward to, if any.
    pub fn redo(&mut self) -> Option<Arrangement> {
        let next = self.future.pop()?;
        if let Some(current) = self.current.replace(next.clone()) {
            self.past.push(current);
        }
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    // Not `super::*`: that would bring GPUI's `test` attribute over the built-in one.
    use super::{Arrangement, History, LAYOUT_VERSION, PanelKind, SavedLayout, SavedWorkspaces, Workspace, read_saved_from, read_workspaces_from};
    use crate::skin::{Labels, SavedStrip, Side, Strip};
    use std::collections::BTreeMap;
    use gpui_kit::base::dock::{DockAreaState, PanelInfo, PanelState};

    /// A layout built from the dock's own state types; `tab` tells them apart.
    fn state(version: usize, tab: usize) -> DockAreaState {
        DockAreaState {
            version: Some(version),
            center: PanelState {
                panel_name: "tabs".into(),
                children: Vec::new(),
                info: PanelInfo::Tabs { active_index: tab },
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_saved_layout_of_another_version_is_set_aside_with_a_reason() {
        let json = serde_json::to_string(&state(LAYOUT_VERSION + 1, 1)).unwrap();
        let err = read_saved_from(Some(&json)).unwrap_err();
        assert_eq!(err, SavedLayout::OtherVersion(Some(LAYOUT_VERSION + 1)));
        assert!(err.explain().unwrap().contains("another version"));
    }

    fn leaf(name: &str) -> PanelState {
        PanelState { panel_name: name.into(), children: Vec::new(), info: PanelInfo::Panel(serde_json::Value::Null) }
    }

    fn group(names: &[&str], active_index: usize) -> PanelState {
        PanelState { panel_name: "TabPanel".into(), children: names.iter().map(|n| leaf(n)).collect(), info: PanelInfo::Tabs { active_index } }
    }

    fn side_by_side(children: Vec<PanelState>, sizes: &[f32]) -> PanelState {
        let sizes = sizes.iter().map(|s| gpui_kit::px(*s)).collect();
        PanelState { panel_name: "StackPanel".into(), children, info: PanelInfo::Stack { sizes, axis: 0 } }
    }

    fn holding(center: PanelState) -> DockAreaState {
        DockAreaState { version: Some(LAYOUT_VERSION), center, ..Default::default() }
    }

    /// A panel can be taken out of the program after layouts naming it were saved.
    #[test]
    fn a_saved_panel_this_build_does_not_have_is_left_out_and_named() {
        let was = side_by_side(vec![group(&["functions"], 0), group(&["gone", "graph", "linear"], 2), group(&["gone"], 0)], &[200., 500., 300.]);
        let only = holding(group(&["gone"], 0));
        let saved = SavedWorkspaces {
            workspaces_version: 1,
            current: Workspace::Static,
            layouts: BTreeMap::from([(Workspace::Static, holding(was)), (Workspace::Graph, only)]),
            strips: BTreeMap::from([(Workspace::Static, vec![strip(&["gone", "graph", "linear"], Side::Left)])]),
        };
        let (read, note) = read_workspaces_from(Some(&serde_json::to_string(&saved).unwrap())).unwrap();
        let now = side_by_side(vec![group(&["functions"], 0), group(&["graph", "linear"], 1)], &[200., 500.]);
        assert_eq!(read.layouts.get(&Workspace::Static), Some(&holding(now)), "the rest stays as it was, the shown tab included");
        assert_eq!(read.strips[&Workspace::Static], [strip(&["graph", "linear"], Side::Left)], "the group keeps its tabs' side");
        assert!(!read.layouts.contains_key(&Workspace::Graph), "a workspace with nothing left starts from its default");
        assert!(note.unwrap().ends_with("left out: gone."));

        let shown = SavedWorkspaces::new(Workspace::Static, BTreeMap::from([(Workspace::Static, Arrangement::plain(holding(group(&["graph", "gone"], 1))))]));
        let (read, _) = read_workspaces_from(Some(&serde_json::to_string(&shown).unwrap())).unwrap();
        assert_eq!(read.layouts[&Workspace::Static].center, group(&["graph"], 0), "the shown one gone, another is shown");
    }

    #[test]
    fn a_damaged_layout_file_is_reported_not_loaded() {
        let err = read_saved_from(Some("{ not json")).unwrap_err();
        assert!(matches!(err, SavedLayout::Unreadable(_)), "{err:?}");
        assert_eq!(read_saved_from(None).unwrap_err().explain(), None, "no file is not worth a message");
    }

    #[test]
    fn every_panel_has_its_own_saved_name_and_the_first_three_keep_theirs() {
        let names: Vec<&str> = PanelKind::ALL.iter().map(|k| k.name()).collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{names:?}");
        // Layouts saved before the other panels existed name these three.
        assert_eq!(&names[..3], ["functions", "decompiler", "disassembly"]);
        for kind in PanelKind::ALL {
            assert_eq!(PanelKind::from_name(kind.name()), Some(kind));
        }
    }

    /// `state(version, tab)` with no group's tabs moved.
    fn plain(version: usize, tab: usize) -> Arrangement {
        Arrangement::plain(state(version, tab))
    }

    fn strip(panels: &[&str], side: Side) -> SavedStrip {
        SavedStrip { panels: panels.iter().map(|p| p.to_string()).collect(), strip: Strip { side, labels: Labels::Auto } }
    }

    #[test]
    fn undo_and_redo_walk_the_recorded_layouts() {
        let (a, b, c) = (plain(LAYOUT_VERSION, 1), plain(LAYOUT_VERSION, 2), plain(LAYOUT_VERSION, 3));
        let mut h = History::default();
        h.record(a.clone());
        h.record(b.clone());
        h.record(b.clone()); // loading a snapshot reports a change; it is not a step
        h.record(c.clone());
        assert_eq!(h.undo(), Some(b.clone()));
        assert_eq!(h.undo(), Some(a.clone()));
        assert_eq!(h.undo(), None);
        assert_eq!(h.redo(), Some(b.clone()));
        h.record(a.clone()); // a new edit forks history
        assert_eq!(h.redo(), None);
        assert_eq!(h.undo(), Some(b));
    }

    #[test]
    fn moving_a_groups_tabs_is_a_step_of_its_own() {
        let top = plain(LAYOUT_VERSION, 1);
        let left = Arrangement { strips: vec![strip(&["bookmarks", "xrefs"], Side::Left)], ..top.clone() };
        let mut h = History::default();
        h.record(top.clone());
        h.record(left.clone());
        assert_eq!(h.undo(), Some(top), "the same dock layout with the tabs back on top");
        assert_eq!(h.redo(), Some(left));
    }

    #[test]
    fn strips_are_kept_per_workspace_and_a_file_without_them_still_reads() {
        let decompile = Arrangement { strips: vec![strip(&["console", "hex"], Side::Bottom)], ..plain(LAYOUT_VERSION, 1) };
        let arrangements = BTreeMap::from([(Workspace::Decompile, decompile.clone()), (Workspace::Graph, plain(LAYOUT_VERSION, 2))]);
        let json = serde_json::to_string(&SavedWorkspaces::new(Workspace::Graph, arrangements)).unwrap();
        let (saved, _) = read_workspaces_from(Some(&json)).unwrap();
        let back = saved.arrangements();
        assert_eq!(back.get(&Workspace::Decompile), Some(&decompile));
        assert_eq!(back.get(&Workspace::Graph), Some(&plain(LAYOUT_VERSION, 2)));
        // Written before tabs could move: no `strips` at all.
        let old = format!(
            r#"{{"workspaces_version":1,"current":"static","layouts":{{"static":{}}}}}"#,
            serde_json::to_string(&state(LAYOUT_VERSION, 1)).unwrap()
        );
        let (saved, _) = read_workspaces_from(Some(&old)).unwrap();
        assert_eq!(saved.arrangements().get(&Workspace::Static), Some(&plain(LAYOUT_VERSION, 1)));
    }

    #[test]
    fn a_layout_saved_before_workspaces_becomes_the_decompile_workspace() {
        let single = state(LAYOUT_VERSION, 2);
        let json = serde_json::to_string(&single).unwrap();
        let (saved, note) = read_workspaces_from(Some(&json)).unwrap();
        assert_eq!(saved.current, Workspace::Decompile);
        assert_eq!(saved.layouts.get(&Workspace::Decompile), Some(&single), "nothing the user arranged is lost");
        assert_eq!(note, None);
    }

    #[test]
    fn workspaces_read_back_and_a_stale_one_starts_from_its_default() {
        let graph = Arrangement { strips: vec![strip(&["graph"], Side::Right)], ..plain(LAYOUT_VERSION + 1, 1) };
        let layouts = BTreeMap::from([(Workspace::Static, plain(LAYOUT_VERSION, 1)), (Workspace::Graph, graph)]);
        let json = serde_json::to_string(&SavedWorkspaces::new(Workspace::Static, layouts)).unwrap();
        let (saved, note) = read_workspaces_from(Some(&json)).unwrap();
        assert_eq!(saved.current, Workspace::Static);
        assert!(saved.layouts.contains_key(&Workspace::Static));
        assert!(!saved.layouts.contains_key(&Workspace::Graph), "a layout of another version is not loaded");
        assert!(!saved.strips.contains_key(&Workspace::Graph), "nor the strips that went with it");
        assert!(note.unwrap().contains("Graph"));
        for w in Workspace::ALL {
            assert_eq!(Workspace::from_name(w.name()), Some(w));
        }
    }
}
