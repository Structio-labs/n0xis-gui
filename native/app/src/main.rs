// Copyright (c) 2026 Tymofii Kosovskyi
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! N0xis desktop GUI on GPUI. What it has to reach is listed in
//! `docs/CURRENT-UI.md`; the engine always runs as a separate process.

mod appearance;
mod assets;
mod bookmarks;
mod config;
mod console;
mod context;
mod decompiler;
mod disassembly;
mod edits;
mod functions;
mod graph;
mod graph_layout;
mod hex;
mod keymap;
mod layout;
mod linear;
mod look;
mod menus;
mod nav;
mod next_start;
mod palette;
mod panel;
mod prefs;
mod project;
mod prompt;
mod recent;
mod scanner;
mod search;
mod settings;
mod skin;
mod strings;
mod triage;
mod types;
mod variables;
mod workbench;
mod xrefs;

use std::path::PathBuf;

use gpui_kit::component::{Theme, ThemeMode, TitleBar};
use gpui_kit::*;

gpui_kit::actions!(
    n0xis,
    [
        Quit,
        Open,
        About,
        ResetLayout,
        UndoLayout,
        RedoLayout,
        ToggleBookmark,
        Rename,
        Comment,
        SetType,
        SetReturnType,
        ClearAnnotations,
        UndoEdit,
        RedoEdit,
        GoTo,
        GoBack,
        GoForward,
        OpenSettings,
        RunAnalysis,
        CommandPalette,
        CloseTarget,
        FindInImage,
        RecognizeConstants,
        KeyboardShortcuts,
        ScanProcess,
        ClearCaches,
    ]
);

/// The name the desktop knows the application by: its desktop entry is `linux/pro.n0xis.gui.desktop`.
const APP_ID: &str = "pro.n0xis.gui";

fn main() {
    // `n0xis-ui <binary>` opens it straight away, from a terminal or a file manager.
    let target = std::env::args_os().nth(1).map(PathBuf::from);
    gpui_kit::application().with_assets(assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        layout::register_panels(cx);
        // Fixed plumbing, not commands: the console's history keys and the
        // listing's copy. The commands' keys come from `keymap`, one table that
        // also drives the editor in Settings ▸ Keys.
        cx.bind_keys([
            KeyBinding::new("up", console::HistoryPrevious, Some("Console > Input")),
            KeyBinding::new("down", console::HistoryNext, Some("Console > Input")),
            KeyBinding::new("ctrl-c", gpui_kit::component::input::Copy, Some(linear::KEY_CONTEXT)),
        ]);
        let mut startup_notes = appearance::init(cx);
        let (recent, recent_problem) = recent::Recent::read();
        cx.set_global(recent);
        startup_notes.extend(recent_problem);
        let (prefs, prefs_problem) = prefs::Prefs::read();
        cx.set_global(prefs);
        startup_notes.extend(prefs_problem);
        let (keys, keys_problem) = keymap::Keymap::read();
        cx.set_global(keys);
        startup_notes.extend(keys_problem);
        startup_notes.extend(keymap::install(cx));
        startup_notes.extend(next_start::take());
        cx.on_action(|_: &Quit, cx: &mut App| cx.quit());
        // One window: closing it ends the app instead of leaving a headless process.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(900.), px(600.))),
            // On Linux the window draws its own frame, so the title bar below is
            // the only one: menus, target and window controls in one strip. On
            // Windows and macOS the title bar options already hide the system one.
            #[cfg(target_os = "linux")]
            window_decorations: Some(WindowDecorations::Client),
            #[cfg(target_os = "linux")]
            window_background: WindowBackgroundAppearance::Transparent,
            // Wayland finds the icon through the desktop entry of this name
            // (`linux/`), X11 asks the window, Windows reads the executable.
            app_id: Some(APP_ID.into()),
            #[cfg(target_os = "linux")]
            icon: image::load_from_memory(assets::APP_ICON_PNG).ok().map(|icon| std::sync::Arc::new(icon.into_rgba8())),
            ..TitleBar::window_options()
        };
        let opening = gpui_kit::open_window(options, cx, move |window, cx| {
            window.set_window_title("N0xis");
            cx.new(|cx| workbench::Workbench::new(target, startup_notes, window, cx))
        });
        cx.spawn(async move |cx| {
            let (window, workbench) = opening.await.expect("open the main window");
            window
                .update(cx, |_, window, cx| {
                    window.activate_window();
                    // Keyboard shortcuts and menu actions reach the workbench through focus.
                    workbench.read(cx).focus_handle(cx).focus(window, cx);
                })
                .ok();
        })
        .detach();
        cx.activate(true);
    });
}
