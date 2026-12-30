//! atw — Astock Trading Workbench. Rust + GPUI 0.3 + GPUI Component native A-share research terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod chart;
mod icons;
mod pages;
mod state;
mod theme;
mod widgets;

use gpui::{prelude::*, px, size, App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions};
use state::AtwApp;
use std::borrow::Cow;

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit_assets::AllAssets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            let fonts: Vec<Cow<'static, [u8]>> = vec![
                Cow::Borrowed(&include_bytes!("../assets/Manrope.ttf")[..]),
                Cow::Borrowed(&include_bytes!("../assets/JetBrainsMono.ttf")[..]),
            ];
            if let Err(e) = cx.text_system().add_fonts(fonts) {
                eprintln!("failed to load bundled open-source fonts: {e}");
            }
            cx.bind_keys([
                KeyBinding::new("backspace", state::atw_input::InputBackspace, Some("TextInput")),
                KeyBinding::new("delete", state::atw_input::InputDelete, Some("TextInput")),
                KeyBinding::new("left", state::atw_input::InputLeft, Some("TextInput")),
                KeyBinding::new("right", state::atw_input::InputRight, Some("TextInput")),
                KeyBinding::new("home", state::atw_input::InputHome, Some("TextInput")),
                KeyBinding::new("end", state::atw_input::InputEnd, Some("TextInput")),
                KeyBinding::new("enter", state::atw_input::InputSubmit, Some("TextInput")),
                KeyBinding::new("ctrl-a", state::atw_input::InputSelectAll, Some("TextInput")),
                KeyBinding::new("ctrl-v", state::atw_input::InputPaste, Some("TextInput")),
                KeyBinding::new("ctrl-c", state::atw_input::InputCopy, Some("TextInput")),
                KeyBinding::new("ctrl-x", state::atw_input::InputCut, Some("TextInput")),
                KeyBinding::new("ctrl-k", state::atw_app::FocusSearch, None),
            ]);
            let (w, h) = (1180.0f32, 760.0f32);
            let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Maximized(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("atw — A股智能投研终端".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(1000.0), px(620.0))),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                let app = cx.new(AtwApp::new);
                app.update(cx, |app, cx| {
                    app.observe_appearance(window, cx);
                    app.bootstrap(cx);
                });
                cx.new(|cx| gpui_component::Root::new(app, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
