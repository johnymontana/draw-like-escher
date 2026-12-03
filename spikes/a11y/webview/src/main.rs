//! Accessibility spike, optional comparator D: one lesson step and the record
//! form as local HTML in the system web view (tao + wry; WKWebView on macOS).
//! The page is inlined; nothing is fetched and nothing is saved to disk.

use base64::Engine as _;
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

static OBSERVE_PNG: &[u8] = include_bytes!("../../../../content/studio/mug/art/observe.png");
static PAGE: &str = include_str!("page.html");

fn main() -> wry::Result<()> {
    let png = base64::engine::general_purpose::STANDARD.encode(OBSERVE_PNG);
    let html = PAGE.replace("{{OBSERVE_PNG}}", &png);
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Drawing Studio spike D (wry 0.58 web view)")
        .with_inner_size(tao::dpi::LogicalSize::new(940.0, 720.0))
        .build(&event_loop)
        .unwrap();
    let _webview = WebViewBuilder::new().with_html(html).build(&window)?;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    });
}
