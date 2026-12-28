//! atw — Astock Trading Workbench. Rust + GPUI native A-share research terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod chart;
mod pages;
mod state;
mod theme;
mod widgets;

use gpui::{div, prelude::*, px, rgb, size, App, Application, Bounds, Context, Render, TitlebarOptions, Window, WindowBounds, WindowOptions};
use state::AtwApp;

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
            .font_family("Microsoft YaHei UI")
            .child(self.app.clone())
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let (w, h) = (1180.0f32, 760.0f32);
        let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Maximized(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("atw — Astock Trading Workbench".into()),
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
