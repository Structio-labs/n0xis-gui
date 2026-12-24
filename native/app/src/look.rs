// Copyright (c) 2026 Tymofii Kosovskyi
// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0

//! The app's look in one place: the sizes and the few shapes the first GUI's
//! stylesheet (`ui/styles.css`) is made of. Colours come from the theme, which
//! is built from the same stylesheet; this is what a theme does not hold.
//!
//! The window is darker than what stands on it: each group of panels is a card
//! with round corners, and between two cards the window shows. A row, a tab or
//! a button that is on is marked with the accent colour.

use gpui_kit::base::{
    ResizeHandleContext, ResizeHandleState, Scrollbar, ScrollbarHandle, ScrollbarMode, ScrollbarThumbStyle, Selectable as _, Theme as BaseTheme,
};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Half the room between two cards, or a card and the edge of the window: each
/// keeps it on its own side, so any two make a whole one.
const HALF_GAP: Pixels = px(4.);
/// What a card's content keeps clear: its half of the gap, and its border.
pub const CARD_INSET: Pixels = px(5.);
const CARD_RADIUS: Pixels = px(9.);
/// Inside the border the corner is one pixel tighter.
pub const INNER_RADIUS: Pixels = px(8.);
/// Tabs, rows, small buttons.
pub const RADIUS: Pixels = px(6.);

/// The row above a card's content, and a strip of tabs across it.
pub const BAR: Rems = rems(2.);
/// A tab, and the marker at the start of a header.
pub const CHIP: Rems = rems(1.5);
pub const MARKER: Rems = rems(1.25);
/// The cross on a tab.
pub const CLOSE: Rems = rems(1.);
/// A strip of tabs down a side: icons alone, and icons with names.
pub const ICON_STRIP: Rems = rems(2.);
pub const NAME_STRIP: Rems = rems(9.5);
/// The rows of the window itself: menus, and the state of the engine.
pub const TITLE: Rems = rems(2.5);
pub const STATUS: Rems = rems(1.625);
/// The row of workspaces under the menus, and one of its tabs.
pub const WORKSPACES: Rems = rems(2.25);
pub const WORKSPACE_TAB: Rems = rems(2.);
/// The room a scrollbar has beside what it scrolls, and the thumb in it.
const SCROLL_LANE: Pixels = px(9.);
const SCROLL_THUMB: Pixels = px(5.);
const SCROLL_THUMB_LEAST: Pixels = px(28.);
/// The same for a strip of tabs: what the strip keeps clear along its edge.
const TAB_SCROLL: Pixels = px(3.);
/// How far the line on a divider stops short of the ends of the divider.
const DIVIDER_SHORT: Pixels = px(14.);

/// Give every scrollbar the shape of the first GUI's, those inside the kit's
/// own widgets included: thin, round, and shown all the time.
///
/// The kit builds the theme its scrollbars read anew on every change of the
/// app's theme, so this has to follow each one.
pub fn shape_scrollbars(cx: &mut App) {
    fn shape(cx: &mut App) {
        let theme = &BaseTheme::global(cx).scrollbar;
        // The kit's own choice is never this one, so a theme that has it is
        // one shaped here, and the change made below ends with it.
        if theme.mode() == ScrollbarMode::Always {
            return;
        }
        let thumb = |style: ScrollbarThumbStyle| {
            style.width(SCROLL_THUMB).inset((SCROLL_LANE - SCROLL_THUMB) / 2.).radius(SCROLL_THUMB / 2.).min_length(SCROLL_THUMB_LEAST)
        };
        let styles = theme.styles().clone();
        let styles = styles
            .track(|style| style.width(SCROLL_LANE))
            .track_active(|style| style.border_color(transparent_black()))
            .thumb(thumb)
            .thumb_hover(thumb)
            .thumb_active(thumb);
        let shaped = theme.clone().with_mode(ScrollbarMode::Always).with_styles(styles);
        BaseTheme::global_mut(cx).scrollbar = shaped;
    }
    shape(cx);
    cx.observe_global::<BaseTheme>(shape).detach();
}

/// `content`, which scrolls down by `handle`, and its scrollbar: in a lane of
/// its own at the right, never over the content. The caller sizes the pair.
#[track_caller]
pub fn scrolls<H: ScrollbarHandle + Clone>(content: impl IntoElement + Styled, handle: &H) -> Div {
    let turned = handle.clone();
    let bar = Scrollbar::vertical(handle).viewport_from_layout();
    div().flex().child(content.flex_1().min_w_0()).child(
        div()
            .relative()
            .flex_none()
            .w(SCROLL_LANE)
            .child(bar)
            // The lane is beside the content, so a wheel turned over it does
            // not reach the content by itself.
            .on_scroll(move |event, window, _| {
                let least = turned.viewport_bounds().size.height - turned.content_size().height;
                let mut offset = turned.offset();
                offset.y = (offset.y + event.delta.pixel_delta(window.line_height()).y).clamp(least.min(px(0.)), px(0.));
                turned.set_offset(offset);
                window.refresh();
            }),
    )
}

/// A strip of tabs with the scrollbar of `handle` along its edge: under tabs
/// side by side, to the right of tabs one above another. The strip keeps that
/// edge clear, so no tab is under it.
#[track_caller]
pub fn tabs_scroll(strip: impl IntoElement, handle: &ScrollHandle, axis: Axis) -> Div {
    let bar = match axis {
        Axis::Horizontal => Scrollbar::horizontal(handle),
        Axis::Vertical => Scrollbar::vertical(handle),
    };
    let thumb = |style: ScrollbarThumbStyle| style.width(TAB_SCROLL).inset(px(0.)).radius(TAB_SCROLL / 2.);
    let bar = bar.viewport_from_layout().styles(|styles| styles.track(|style| style.width(TAB_SCROLL)).thumb(thumb));
    let lane = div().absolute().bottom_0().right_0().child(bar);
    div().relative().flex().h_full().child(strip).child(match axis {
        Axis::Horizontal => lane.left_0().h(TAB_SCROLL),
        Axis::Vertical => lane.top_0().w(TAB_SCROLL),
    })
}

/// The colour between and around the cards.
pub fn window(cx: &App) -> Hsla {
    cx.theme().title_bar
}

/// The colour of a card's header and of its strip of tabs.
pub fn bar(cx: &App) -> Hsla {
    cx.theme().secondary
}

/// The dock as a whole: the other half of the gap at the window's edges.
pub fn desk(frame: Stateful<Div>, cx: &App) -> Stateful<Div> {
    frame.bg(window(cx)).p(HALF_GAP)
}

/// A group drawn as a card. The card itself is laid under the group's content,
/// which the padding keeps off the gap and the border.
pub fn card(frame: Stateful<Div>, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    frame.relative().bg(window(cx)).p(CARD_INSET).child(
        div()
            .absolute()
            .top(HALF_GAP)
            .left(HALF_GAP)
            .right(HALF_GAP)
            .bottom(HALF_GAP)
            .rounded(CARD_RADIUS)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background),
    )
}

/// The card's lower corners, drawn over its content. GPUI clips to rectangles,
/// so without them a list or a page of code would stick out of a round corner.
/// `left` and `right`: whether that corner of the content is the card's own,
/// and not one beside a strip of tabs.
pub fn lower_corners(left: bool, right: bool, cx: &App) -> Div {
    // A ring as wide as half the gap in the window's colour, then the border.
    // Its upper corners and its straight sides lie outside the content, which
    // clips them away.
    let outer = CARD_RADIUS + HALF_GAP;
    div()
        .absolute()
        .top(-(outer + outer))
        .left(-CARD_INSET)
        .right(-CARD_INSET)
        .bottom(-CARD_INSET)
        .border(HALF_GAP)
        .border_color(window(cx))
        .when(left, |ring| ring.rounded_bl(outer))
        .when(right, |ring| ring.rounded_br(outer))
        .child(
            div()
                .size_full()
                .border_1()
                .border_color(cx.theme().border)
                .when(left, |edge| edge.rounded_bl(CARD_RADIUS))
                .when(right, |edge| edge.rounded_br(CARD_RADIUS)),
        )
}

/// What a divider draws: nothing until the pointer is on it, then a line.
pub fn divider(handle: &ResizeHandleContext, cx: &App) -> AnyElement {
    let on = handle.state() != ResizeHandleState::Idle;
    let line = div().flex_none().rounded(px(1.)).when(on, |line| line.bg(cx.theme().primary));
    // The room the dock gives is one pixel across, in the middle of the gap.
    let room = div().flex_none();
    match handle.axis() {
        Axis::Horizontal => room.w(px(1.)).h_full().py(DIVIDER_SHORT).child(line.w(px(2.)).h_full()),
        Axis::Vertical => room.h(px(1.)).w_full().px(DIVIDER_SHORT).child(line.h(px(2.)).w_full()),
    }
    .into_any_element()
}

/// A tab on a strip: a chip, outlined with the accent when it is the one shown.
pub fn tab_chip<E: Styled + InteractiveElement + gpui_kit::prelude::FluentBuilder>(tab: E, shown: bool, cx: &App) -> E {
    let theme = cx.theme();
    let hover = theme.secondary_active;
    tab.flex()
        .flex_none()
        .items_center()
        .h(CHIP)
        .rounded(RADIUS)
        .border_1()
        .text_xs()
        .cursor_pointer()
        .map(|tab| match shown {
            true => tab.bg(theme.background).text_color(theme.tab_active_foreground).border_color(theme.primary),
            false => tab.text_color(theme.tab_foreground).border_color(transparent_black()).hover(move |s| s.bg(hover)),
        })
}

/// A choice among a few in a row of buttons, outlined, with the accent on the
/// one that is on.
pub fn pill(button: Button, on: bool, cx: &App) -> Button {
    let theme = cx.theme();
    let button = button.xsmall().ghost().selected(on).rounded(RADIUS).border_1();
    match on {
        true => button.border_color(theme.primary_active).text_color(theme.primary).bg(theme.primary.opacity(0.08)),
        false => button.border_color(theme.border).text_color(theme.secondary_foreground),
    }
}

/// The app's sign at the start of the title bar: its icon, in its own colours in every theme.
pub fn mark() -> Img {
    img(crate::assets::APP_ICON).flex_none().size(rems(1.5))
}

/// One of the tabs of the row of workspaces. The one shown opens into what is
/// under it: it covers the row's lower line, and carries `accent` on top.
pub fn workspace_tab(tab: gpui_kit::base::Tab, shown: bool, accent: Hsla, cx: &App) -> gpui_kit::base::Tab {
    let theme = cx.theme();
    let hover = theme.foreground;
    tab.relative()
        .flex()
        .items_center()
        .h(WORKSPACE_TAB)
        .px_3()
        .text_sm()
        .rounded_t(px(7.))
        .border_1()
        .border_b_0()
        .cursor_pointer()
        .map(|tab| match shown {
            true => tab
                .bg(theme.background)
                .text_color(theme.foreground)
                .border_color(theme.border)
                .child(div().absolute().top_0().left(px(11.)).right(px(11.)).h(px(2.)).rounded(px(1.)).bg(accent)),
            false => tab.text_color(theme.tab_foreground).border_color(transparent_black()).hover(move |s| s.text_color(hover)),
        })
}

/// A row of a list, `inset` from the card's edges so its corners show.
pub fn row(id: impl Into<ElementId>, height: impl Into<Length> + Clone, selected: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let hover = theme.list_hover;
    h_flex()
        .id(id)
        .w_full()
        .h(height)
        .px_2()
        .gap_2()
        .rounded(RADIUS)
        .when(selected, |row| row.bg(theme.list_active))
        .when(!selected, |row| row.hover(move |s| s.bg(hover)))
}

#[cfg(test)]
mod tests {
    // Not `super::*`: that would bring GPUI's `test` attribute over the built-in one.
    use super::{BaseTheme, CARD_INSET, CARD_RADIUS, HALF_GAP, INNER_RADIUS, SCROLL_LANE, ScrollbarMode, scrolls, shape_scrollbars};
    use gpui_kit::component::Theme;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _,
        Pixels, Render, ScrollDelta, ScrollHandle, ScrollEvent, StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, WindowBounds, WindowOptions, div,
        point, px, size,
    };

    /// Written as numbers, because sizes cannot be added in a constant.
    #[test]
    fn two_cards_make_one_gap_and_a_card_keeps_its_border_clear() {
        assert_eq!(HALF_GAP + px(1.), CARD_INSET);
        assert_eq!(INNER_RADIUS + px(1.), CARD_RADIUS);
    }

    /// Text 1000 high in a view 200 high and 100 wide.
    struct Long(ScrollHandle);

    impl Render for Long {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let text = div().id("text").overflow_y_scroll().track_scroll(&self.0).child(div().h(px(1000.)));
            scrolls(text, &self.0).w(px(100.)).h(px(200.))
        }
    }

    /// The kit writes its own shape over ours with every change of the theme;
    /// a zoom is one.
    #[gpui_kit::test]
    fn the_scrollbars_keep_their_shape_when_the_theme_changes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            assert_ne!(BaseTheme::global(cx).scrollbar.mode(), ScrollbarMode::Always, "the kit's own, or there is nothing to test");
            shape_scrollbars(cx);
        });
        for size in [15., 16.] {
            cx.update(|cx| Theme::update(cx, |theme| theme.font_size = px(size)));
            cx.run_until_parked();
            cx.update(|cx| assert_eq!(BaseTheme::global(cx).scrollbar.mode(), ScrollbarMode::Always, "after font size {size}"));
        }
    }

    #[gpui_kit::test]
    fn the_thumb_drags_the_text_and_a_wheel_over_it_turns_the_text(cx: &mut TestAppContext) {
        let scroll = ScrollHandle::new();
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            shape_scrollbars(cx);
            let bounds = Bounds { origin: point(px(0.), px(0.)), size: size(px(400.), px(300.)) };
            let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
            let scroll = scroll.clone();
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Long(scroll)))
        });
        let (window, _) = cx.foreground_executor().block_test(opening).expect("a test window");
        let act = |cx: &mut TestAppContext, act: &dyn Fn(&mut Window, &mut gpui_kit::App)| -> Pixels {
            cx.update_window(window, |_, window, cx| {
                window.render_frame(cx);
                act(window, cx);
                window.render_frame(cx);
            })
            .expect("open");
            cx.run_until_parked();
            scroll.offset().y
        };
        // In the lane, on the thumb: a fifth of the view is shown, so the thumb
        // is a fifth of the lane, at its top.
        let x = px(100.) - SCROLL_LANE / 2.;
        let at = act(cx, &|window, cx| {
            window.dispatch_event(
                gpui_kit::PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Left, position: point(x, px(20.)), click_count: 1, ..Default::default() }),
                cx,
            );
        });
        assert_eq!(at, px(0.), "a press on the thumb moves nothing");
        let at = act(cx, &|window, cx| {
            let moved = MouseMoveEvent { position: point(x, px(100.)), pressed_button: Some(MouseButton::Left), modifiers: Modifiers::default() };
            window.dispatch_event(gpui_kit::PlatformInput::MouseMove(moved), cx);
        });
        assert_eq!(at, px(-400.), "half the way of the thumb is half the way of the text");
        act(cx, &|window, cx| {
            window.dispatch_event(gpui_kit::PlatformInput::MouseUp(MouseUpEvent { button: MouseButton::Left, position: point(x, px(100.)), ..Default::default() }), cx);
        });
        let turn = |by: f32| {
            move |window: &mut Window, cx: &mut gpui_kit::App| {
                let turned = ScrollEvent { position: point(x, px(20.)), delta: ScrollDelta::Pixels(point(px(0.), px(by))), ..Default::default() };
                window.dispatch_event(gpui_kit::PlatformInput::Scroll(turned), cx);
            }
        };
        assert_eq!(act(cx, &turn(-50.)), px(-450.));
        assert_eq!(act(cx, &turn(-5000.)), px(-800.), "no further than the end");
    }
}
