//! A one-line status strip above the transcript.
//!
//! It exists for states the transcript cannot show: the window itself is fine
//! but the process behind it is gone. The strip never floats over content; it
//! pushes the transcript down and stays until the state changes, so a prompt
//! typed while it is up cannot look like it landed.

use std::rc::Rc;

use gpui::{AnyElement, App, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::icons::icon;
use crate::theme::Theme;

/// What the strip's only action does. The view cannot end the app on its own;
/// the composition root hands this in.
pub(crate) type QuitHandler = Rc<dyn Fn(&mut Window, &mut App)>;

pub(crate) fn status_banner(theme: &Theme, reason: &str, on_quit: QuitHandler) -> AnyElement {
    div()
        .w_full()
        .flex_shrink_0()
        .px(px(24.))
        .py(px(9.))
        .flex()
        .items_center()
        .gap(px(8.))
        .bg(theme.surface)
        .border_b_1()
        .border_color(theme.border)
        .child(icon("icons/alert.svg", 13., theme.accent))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(theme.text)
                .child(SharedString::from(reason.to_owned())),
        )
        .child(
            div()
                .id("status-quit")
                .h(px(26.))
                .px(px(10.))
                .rounded(px(7.))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(px(12.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .hover(|style| style.bg(theme.chip).text_color(theme.text))
                .active(|style| style.opacity(0.8))
                .child("Quit")
                .on_click(move |_, window, cx| on_quit(window, cx)),
        )
        .into_any_element()
}
