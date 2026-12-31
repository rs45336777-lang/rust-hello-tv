use gpui_webos::gpui::{
    FocusHandle, KeyDownEvent, QuitMode, SharedString,
    Window, WindowOptions, div, prelude::*, px, rgb,
};

struct HelloTV {
    focus: FocusHandle,
    label: SharedString,
}

impl Render for HelloTV {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(rgb(0x101820))
            .text_color(rgb(0x55e6a5))
            .text_size(px(42.0))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, _, cx| {
                let key = event.keystroke.key.as_str();
                if key != "escape" {
                    view.label = format!("Tecla: {key}").into();
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .child("RUST NATIVO FUNCIONANDO")
            .child(
                div()
                    .text_size(px(26.0))
                    .text_color(rgb(0xffffff))
                    .child(self.label.clone())
            )
    }
}

fn main() -> anyhow::Result<()> {
    gpui_webos::application()?
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            cx.open_window(WindowOptions::default(), |window, cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                cx.new(|_| HelloTV {
                    focus,
                    label: "Pressione OK no controle".into(),
                })
            })
            .detach_and_log_err(cx);
        });
    Ok(())
}
