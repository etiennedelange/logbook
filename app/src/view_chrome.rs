//! The window's chrome and the pieces every pane shares: the title bar and its caption buttons, plain
//! buttons, and the search box.

use crate::app::Logbook;
use crate::theme::Palette;
use crate::ui::*;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// A caption button's width and the title bar's height, as Windows 11 draws them.
const CAPTION_W: f32 = 46.0;
pub const TITLEBAR_H: f32 = 36.0;

/// Makes an element move the window when dragged. On Windows the system does it from the element's hit
/// region; elsewhere GPUI starts the move itself.
pub fn drag_region(el: Stateful<Div>) -> Stateful<Div> {
    let el = el.window_control_area(WindowControlArea::Drag);
    #[cfg(not(target_os = "windows"))]
    let el = el.on_mouse_down(MouseButton::Left, |ev, window, _| {
        if ev.click_count == 2 {
            window.zoom_window();
        } else {
            window.start_window_move();
        }
    });
    el
}

impl Logbook {
    /// The window's title bar, one strip across the whole window as Windows apps draw it: the app's icon and
    /// name at the start (a drag region, as is all of the empty bar), then the update pill, About and the
    /// caption buttons at the end. The window has no native title bar.
    pub fn title_bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.pal;
        let wide = window.viewport_size().width / self.zoom.max(0.1) >= px(1400.);
        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(u(TITLEBAR_H))
            .bg(p.side)
            .border_b_1()
            .border_color(p.line)
            .child(
                drag_region(div().id("titlebar").test_id("titlebar"))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(u(8.))
                    .pl(u(14.))
                    .child(icon("logbook", 15., p.accent_text))
                    .child(div().text_size(u(12.)).text_color(p.soft).child("Logbook")),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(u(6.))
                    .h_full()
                    .children(self.update_pill(wide, cx))
                    .child(
                        icon_button("about", "help", 15., 28., p, p.side_hover)
                            .tooltip_text("About Logbook (?)")
                            .on_click(cx.listener(|this, _, _, cx| this.set_about(true, cx))),
                    )
                    .child(self.window_controls(window)),
            )
    }

    /// Minimise, maximise and close, the full height of the title bar at its end, as Windows 11's are.
    pub fn window_controls(&self, window: &Window) -> impl IntoElement {
        let p = self.pal;
        let maximized = window.is_maximized();
        let button = move |id: &'static str, glyph: &'static str, area: WindowControlArea, close: bool| {
            let el = div()
                .id(id)
                .test_id(id)
                .w(u(CAPTION_W))
                .h_full()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .text_color(p.soft)
                .hover(
                    move |s| {
                        if close {
                            s.bg(rgb(0xc42b1c)).text_color(white())
                        } else {
                            s.bg(p.side_hover).text_color(p.ink)
                        }
                    },
                )
                .window_control_area(area)
                .child(svg().path(SharedString::from(format!("icons/{glyph}.svg"))).size(u(10.)).text_color(p.soft));
            // Off Windows nothing handles the hit region, so the buttons act on click.
            #[cfg(not(target_os = "windows"))]
            let el = el.on_click(move |_, window, _| match area {
                WindowControlArea::Min => window.minimize_window(),
                WindowControlArea::Max => window.zoom_window(),
                _ => window.remove_window(),
            });
            el
        };
        div()
            .flex()
            .flex_none()
            .self_stretch()
            .child(button("win-min", "win-min", WindowControlArea::Min, false))
            .child(button("win-max", if maximized { "win-restore" } else { "win-max" }, WindowControlArea::Max, false))
            .child(button("win-close", "win-close", WindowControlArea::Close, true))
    }
}

/// A small square icon button (the About `?`, copy, folder, the sidebar footer's).
pub fn icon_button(
    id: impl Into<ElementId>,
    name: &'static str,
    size: f32,
    box_px: f32,
    p: Palette,
    hover_bg: Hsla,
) -> Stateful<Div> {
    icon_button_el(id, icon(name, size, p.mute).into_any_element(), box_px, p, hover_bg)
}

pub fn icon_button_el(
    id: impl Into<ElementId>,
    glyph: AnyElement,
    box_px: f32,
    p: Palette,
    hover_bg: Hsla,
) -> Stateful<Div> {
    let id: ElementId = id.into();
    let tid = format!("{id}");
    div()
        .id(id)
        .test_id(&tid)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(u(box_px))
        .rounded(u(6.))
        .text_color(p.mute)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).text_color(p.soft))
        .child(glyph)
}

/// The button every dialog and empty state uses: `bg-btn`, soft text.
pub fn plain_button(id: impl Into<ElementId>, label: &str, p: Palette) -> Stateful<Div> {
    let id: ElementId = id.into();
    let tid = format!("{id}");
    div()
        .id(id)
        .test_id(&tid)
        .flex()
        .items_center()
        .gap(u(6.))
        .rounded(u(6.))
        .bg(p.btn)
        .px(u(11.))
        .py(u(5.))
        .text_size(u(12.))
        .text_color(p.soft)
        .cursor_pointer()
        .hover(move |s| s.bg(p.btn_hover).text_color(p.ink))
        .child(label.to_string())
}

pub fn accent_button(id: impl Into<ElementId>, label: &str, p: Palette) -> Stateful<Div> {
    let id: ElementId = id.into();
    let tid = format!("{id}");
    div()
        .id(id)
        .test_id(&tid)
        .flex()
        .items_center()
        .gap(u(6.))
        .rounded(u(6.))
        .bg(p.accent)
        .px(u(11.))
        .py(u(5.))
        .text_size(u(12.))
        .font_weight(SEMIBOLD)
        .text_color(p.accent_ink)
        .cursor_pointer()
        .hover(|s| s.opacity(0.92))
        .child(label.to_string())
}

impl Logbook {
    /// The filter box: Esc or × clears it. `searchable` is the one `/` focuses from anywhere.
    pub fn search_box(
        &self,
        input: &Entity<gpui_kit::component::input::InputState>,
        id: &'static str,
        value: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.pal;
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        let input_clone = input.clone();
        let input_focus = input.clone();
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(
                div()
                    .rounded(u(8.))
                    .border_1()
                    .border_color(if focused { p.accent } else { p.line })
                    .bg(p.bg)
                    .py(u(1.))
                    .pl(u(4.))
                    .pr(u(26.))
                    .text_size(u(12.5))
                    .text_color(p.ink)
                    .cursor_text()
                    // A click anywhere in the box focuses it, not just on the text.
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |_, _, window, cx| {
                            input_focus.update(cx, |i, cx| i.focus(window, cx));
                        }),
                    )
                    .child(Input::new(input).appearance(false).cleanable(false)),
            )
            .when(!value.is_empty(), move |this| {
                this.child(
                    div()
                        .id(id)
                        .test_id(id)
                        .absolute()
                        .right(u(3.))
                        .top(u(7.))
                        .size(u(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(u(4.))
                        .text_color(p.mute)
                        .text_size(u(14.))
                        .cursor_pointer()
                        .hover(move |s| s.bg(p.btn).text_color(p.soft))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            input_clone.update(cx, |i, cx| i.set_value("", window, cx));
                            if id == "clear-search" {
                                this.set_query(String::new(), cx);
                            } else {
                                this.repo_query.clear();
                                cx.notify();
                            }
                        }))
                        .child("×"),
                )
            })
    }
}
