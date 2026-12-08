//! A one-line status strip above the composer.
//!
//! It exists for states the transcript cannot show: the window itself is fine
//! but the process behind it is gone. The strip never floats over content; it
//! pushes the transcript down and stays until the state changes, so a prompt
//! typed while it is up cannot look like it landed.

use std::rc::Rc;

use gpui::{AnyElement, App, IntoElement, SharedString, Window, div, prelude::*, px};

use crate::icons::icon;
use crate::theme::Theme;

pub(crate) type BannerAction = Rc<dyn Fn(&mut Window, &mut App)>;

pub(crate) fn status_banner(
    theme: &Theme,
    reason: &str,
    reconnecting: bool,
    on_reconnect: Option<BannerAction>,
    on_quit: BannerAction,
) -> AnyElement {
    let action = |id: &'static str, label: &'static str, primary: bool| {
        div()
            .id(id)
            .h(px(26.))
            .px(px(10.))
            .rounded(px(7.))
            .flex()
            .items_center()
            .cursor_pointer()
            .text_size(px(12.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .when(primary, |button| {
                button.bg(theme.text).text_color(theme.canvas)
            })
            .when(!primary, |button| button.text_color(theme.text_muted))
            .hover(move |style| {
                if primary {
                    style.opacity(0.9)
                } else {
                    style.bg(theme.chip).text_color(theme.text)
                }
            })
            .active(|style| style.opacity(0.8))
            .child(label)
    };

    let reconnect = match (reconnecting, on_reconnect) {
        (true, _) => Some(
            div()
                .px(px(4.))
                .text_size(px(12.))
                .text_color(theme.text_muted)
                .child("Reconnecting…")
                .into_any_element(),
        ),
        (false, Some(on_reconnect)) => Some(
            action("status-reconnect", "Reconnect", true)
                .on_click(move |_, window, cx| on_reconnect(window, cx))
                .into_any_element(),
        ),
        (false, None) => None,
    };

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
        .children(reconnect)
        .child(
            action("status-quit", "Quit", false).on_click(move |_, window, cx| on_quit(window, cx)),
        )
        .into_any_element()
}
