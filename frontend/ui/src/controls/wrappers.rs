// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use gpui_kit::{
    base::{
        AxisExt as _, LogicalStyledExt as _, Slider as BaseSlider, SliderIndicator, SliderThumb,
        SliderTrack, StyledExt as _,
    },
    prelude::FluentBuilder as _,
};

use crate::{
    ActiveTheme, App, Axis, Corners, Disableable, Entity, FocusHandle, Focusable as _, Hsla,
    InputState, IntoElement, IsZero as _, NumberInput, Palette, ParentElement, RenderOnce,
    SharedString, StyleRefinement, Styled, Textarea, TextareaState, Window, div, px, relative, rgb,
    tokens,
};

#[derive(IntoElement)]
pub struct QuietTextarea {
    textarea: Textarea,
    focus: FocusHandle,
    disabled: bool,
}

impl QuietTextarea {
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.textarea = self.textarea.accessibility_id(id);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.textarea = self.textarea.aria_label(label);
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.textarea = self.textarea.readonly(readonly);
        self
    }
}

impl Disableable for QuietTextarea {
    fn disabled(mut self, disabled: bool) -> Self {
        self.textarea = self.textarea.disabled(disabled);
        self.disabled = disabled;
        self
    }
}

impl Styled for QuietTextarea {
    fn style(&mut self) -> &mut StyleRefinement {
        self.textarea.style()
    }
}

impl RenderOnce for QuietTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let focused_color = if theme.is_dark() {
            theme.secondary
        } else {
            theme.background
        };
        let mut area = self
            .textarea
            .appearance(false)
            .rounded(tokens::CONTROL_RADIUS)
            .ps(tokens::INPUT_START, cx)
            .pe(tokens::INPUT_END, cx)
            .py(tokens::TEXTAREA_PAD_Y)
            .text_size(tokens::CONTROL_TEXT)
            .line_height(tokens::CONTROL_LINE)
            .font_weight(tokens::INPUT_WEIGHT)
            .bg(Palette::active(cx).recessed());
        if self.disabled {
            area = area.text_color(rgb(Palette::active(cx).disabled));
        } else if self.focus.is_focused(window) {
            area = area
                .bg(focused_color)
                .shadow(crate::surfaces::focus_shadows(cx));
        } else if theme.is_dark() {
            area = crate::surfaces::highlight_control(area);
        }
        area
    }
}

pub fn quiet_textarea(state: &Entity<TextareaState>, cx: &App) -> QuietTextarea {
    QuietTextarea {
        textarea: Textarea::new(state),
        focus: state.read(cx).focus_handle(cx),
        disabled: false,
    }
}

#[derive(IntoElement)]
pub struct QuietNumberInput {
    inner: NumberInput,
    focus: FocusHandle,
    disabled: bool,
}

impl QuietNumberInput {
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }

    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_id(id);
        self
    }

    pub fn stepper(mut self, stepper: bool) -> Self {
        self.inner = self.inner.stepper(stepper);
        self
    }

    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.inner = self.inner.prefix(prefix);
        self
    }

    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.inner = self.inner.suffix(suffix);
        self
    }
}

impl Disableable for QuietNumberInput {
    fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self.disabled = disabled;
        self
    }
}

impl Styled for QuietNumberInput {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl RenderOnce for QuietNumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let focused_color = if theme.is_dark() {
            theme.secondary
        } else {
            theme.background
        };
        let mut field = self
            .inner
            .appearance(false)
            .h(tokens::CONTROL_HEIGHT)
            .rounded(tokens::CONTROL_RADIUS)
            .ps(tokens::INPUT_START, cx)
            .pe(tokens::INPUT_END, cx)
            .text_size(tokens::CONTROL_TEXT)
            .line_height(tokens::CONTROL_LINE)
            .font_weight(tokens::INPUT_WEIGHT)
            .bg(Palette::active(cx).recessed());
        if self.disabled {
            field = field.text_color(rgb(Palette::active(cx).disabled));
        } else if self.focus.is_focused(window) {
            field = field
                .bg(focused_color)
                .shadow(crate::surfaces::focus_shadows(cx));
        } else if theme.is_dark() {
            field = crate::surfaces::highlight_control(field);
        }
        field
    }
}

pub fn quiet_number_input(state: &Entity<InputState>, cx: &App) -> QuietNumberInput {
    QuietNumberInput {
        inner: NumberInput::new(state),
        focus: state.read(cx).focus_handle(cx),
        disabled: false,
    }
}

#[derive(IntoElement)]
pub struct QuietSlider {
    state: Entity<crate::SliderState>,
    axis: Axis,
    style: StyleRefinement,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    reverse: bool,
    tab_stop: bool,
    tab_index: isize,
}

impl QuietSlider {
    pub fn new(state: &Entity<crate::SliderState>) -> Self {
        Self {
            state: state.clone(),
            axis: Axis::Horizontal,
            style: StyleRefinement::default(),
            disabled: false,
            accessibility_label: None,
            accessibility_id: None,
            reverse: false,
            tab_stop: true,
            tab_index: 0,
        }
    }

    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = tab_index;
        self
    }
}

impl Disableable for QuietSlider {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for QuietSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct SliderTrackSpec<'a> {
    percentage: &'a std::ops::Range<f32>,
    is_range: bool,
    fill: Hsla,
    track: Hsla,
    radius: crate::Pixels,
    start_thumb: Option<SliderThumb>,
    end_thumb: SliderThumb,
}

impl QuietSlider {
    fn focus_handle(&self, window: &mut Window, cx: &mut App) -> FocusHandle {
        let entity_id = self.state.entity_id();
        window
            .use_keyed_state(("slider-focus", entity_id), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    }

    fn thumb(
        &self,
        position: crate::DefiniteLength,
        start: bool,
        fill: Hsla,
        focused: bool,
        cx: &App,
    ) -> SliderThumb {
        let theme = cx.theme();
        let axis = self.axis;
        let thumb_side = tokens::SLIDER_THUMB;
        let thumb = SliderThumb::new(&self.state)
            .axis(axis)
            .start(start)
            .disabled(self.disabled)
            .absolute()
            .when(axis.is_horizontal(), |this| {
                this.top(-(thumb_side - tokens::SLIDER_TRACK_HEIGHT) / 2.)
                    .inset_s(position, cx)
                    .ms(-thumb_side / 2., cx)
            })
            .when(axis.is_vertical(), |this| {
                this.left(-(thumb_side - tokens::SLIDER_TRACK_HEIGHT) / 2.)
                    .bottom(position)
                    .mb(-thumb_side / 2.)
            })
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .rounded_full()
            .size(thumb_side);
        let thumb = if self.disabled {
            thumb
                .bg(rgb(Palette::active(cx).disabled))
                .border_1()
                .border_color(rgb(Palette::active(cx).disabled))
        } else {
            thumb.bg(fill.opacity(0.5)).p(px(1.))
        };
        let thumb = if focused {
            thumb.shadow(crate::surfaces::quiet_focus_shadows(cx))
        } else {
            thumb
        };
        thumb.child(
            div()
                .flex_shrink_0()
                .size_full()
                .rounded_full()
                .bg(if self.disabled {
                    rgb(Palette::active(cx).surface).into()
                } else {
                    theme.switch_thumb
                }),
        )
    }

    fn track(&self, spec: SliderTrackSpec<'_>, cx: &App) -> impl IntoElement + use<> {
        let SliderTrackSpec {
            percentage,
            is_range,
            fill,
            track,
            radius,
            start_thumb,
            end_thumb,
        } = spec;
        let (bar_start, bar_end) = if self.reverse && !is_range {
            (relative(percentage.end), relative(0.))
        } else {
            (relative(percentage.start), relative(1. - percentage.end))
        };
        let track_corners = Corners::all(radius);
        SliderTrack::new(&self.state)
            .axis(self.axis)
            .disabled(self.disabled)
            .flex()
            .when(self.axis.is_horizontal(), |this| {
                this.items_center().h(tokens::SLIDER_THUMB).w_full()
            })
            .when(self.axis.is_vertical(), |this| {
                this.justify_center().w(tokens::SLIDER_THUMB).h_full()
            })
            .flex_shrink_0()
            .child(
                SliderIndicator::new(&self.state)
                    .relative()
                    .when(self.axis.is_horizontal(), |this| {
                        this.w_full().h(tokens::SLIDER_TRACK_HEIGHT)
                    })
                    .when(self.axis.is_vertical(), |this| {
                        this.h_full().w(tokens::SLIDER_TRACK_HEIGHT)
                    })
                    .bg(track)
                    .corner_radii(track_corners)
                    .child(
                        div()
                            .absolute()
                            .when(self.axis.is_horizontal(), |this| {
                                this.h_full().inset_s(bar_start, cx).inset_e(bar_end, cx)
                            })
                            .when(self.axis.is_vertical(), |this| {
                                this.w_full().bottom(bar_start).top(bar_end)
                            })
                            .bg(fill)
                            .rounded_full(),
                    )
                    .children(start_thumb)
                    .child(end_thumb),
            )
    }
}

impl RenderOnce for QuietSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (is_range, percentage) = {
            let state = self.state.read(cx);
            (state.value().is_range(), state.percentage())
        };
        let focus_handle = self.focus_handle(window, cx);
        let theme = cx.theme();
        let colors = Palette::active(cx);
        let fill: Hsla = if self.disabled {
            rgb(colors.disabled).into()
        } else {
            theme.primary
        };
        let track: Hsla = rgb(colors.progress_track).into();
        let focused = !self.disabled && crate::controls::keyboard_focused(&focus_handle, window);
        let radius = if theme.radius.is_zero() {
            px(0.)
        } else {
            tokens::SLIDER_TRACK_HEIGHT / 2.
        };
        let end_thumb = self.thumb(relative(percentage.end), false, fill, focused, cx);
        let start_thumb =
            is_range.then(|| self.thumb(relative(percentage.start), true, fill, false, cx));
        let inner = self.track(
            SliderTrackSpec {
                percentage: &percentage,
                is_range,
                fill,
                track,
                radius,
                start_thumb,
                end_thumb,
            },
            cx,
        );
        BaseSlider::new(&self.state)
            .axis(self.axis)
            .disabled(self.disabled)
            .when(!self.disabled || focus_handle.is_focused(window), |this| {
                this.track_focus(
                    &focus_handle
                        .tab_index(self.tab_index)
                        .tab_stop(self.tab_stop && !self.disabled),
                )
            })
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .when_some(self.accessibility_id, |this, id| this.accessibility_id(id))
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .when(self.axis.is_vertical(), |this| this.h(px(120.)))
            .when(self.axis.is_horizontal(), |this| this.w_full())
            .refine_style(&self.style)
            .text_color(theme.foreground)
            .child(inner)
    }
}

pub fn quiet_slider(state: &Entity<crate::SliderState>) -> QuietSlider {
    QuietSlider::new(state)
}
