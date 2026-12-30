//! atw — Astock Trading Workbench. Rust + GPUI native A-share research terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod chart;
mod icons;
mod pages;
mod state;
mod theme;
mod widgets;

use gpui::{div, prelude::*, px, rgb, size, App, Application, Bounds, Context, KeyBinding, Render, TitlebarOptions, Window, WindowBounds, WindowOptions};
use state::AtwApp;
use std::borrow::Cow;

struct Root {
    app: gpui::Entity<AtwApp>,
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.app.read(cx).theme();
        div()
            .size_full()
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .font_family("Manrope")
            .child(self.app.clone())
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(&include_bytes!("../assets/Manrope.ttf")[..]),
            Cow::Borrowed(&include_bytes!("../assets/JetBrainsMono.ttf")[..]),
            Cow::Borrowed(&include_bytes!("../assets/lucide.ttf")[..]),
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
            KeyBinding::new("secondary-a", state::atw_input::InputSelectAll, Some("TextInput")),
            KeyBinding::new("secondary-v", state::atw_input::InputPaste, Some("TextInput")),
            KeyBinding::new("secondary-c", state::atw_input::InputCopy, Some("TextInput")),
            KeyBinding::new("secondary-x", state::atw_input::InputCut, Some("TextInput")),
            KeyBinding::new("secondary-k", state::atw_app::FocusSearch, None),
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
        cx.open_window(options, |_, cx| {
            let app = cx.new(AtwApp::new);
            app.update(cx, |app, cx| app.bootstrap(cx));
            cx.new(|_| Root { app })
        })
        .expect("无法创建主窗口");
        cx.activate(true);
    });
}
