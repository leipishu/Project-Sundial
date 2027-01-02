// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

pub use crate::controls::actions::{
    Tone, button, choice, choice_tab, icon_button, icon_label_inset,
};
use crate::prelude::*;
pub use crate::settings_controls::{
    AppearancePreview, appearance_choice, preference_row, settings_group,
    settings_group_with_actions, settings_row_with_hint, settings_version,
};
pub use crate::surfaces::{tile_hover, tile_surface};
use crate::{
    ActiveTheme, AnyElement, App, Div, ElementId, Hsla, Icon, div, h_flex, linear_color_stop,
    linear_gradient, rgb, rgba,
};
use gpui_kit::base::ElementExt as _;

pub fn choice_group(
    id: impl Into<ElementId>,
    _: &App,
    items: impl IntoIterator<Item = (bool, AnyElement)>,
) -> crate::Stateful<Div> {
    choice_row(id, items, false)
}

pub fn choice_group_fill(
    id: impl Into<ElementId>,
    _: &App,
    items: impl IntoIterator<Item = (bool, AnyElement)>,
) -> crate::Stateful<Div> {
    choice_row(id, items, true)
}

fn choice_row(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = (bool, AnyElement)>,
    fill: bool,
) -> crate::Stateful<Div> {
    let selected = crate::motion::SelectionBounds::default();
    let bounds = selected.clone();
    h_flex()
        .id(id)
        .relative()
        .gap_1()
        .child(crate::motion::selection_indicator(
            bounds,
            crate::tokens::CONTROL_RADIUS,
        ))
        .children(items.into_iter().map(move |(active, item)| {
            let bounds = selected.clone();
            div()
                .relative()
                .when(fill, |item| item.flex_1())
                .child(item)
                .when(active, move |item| {
                    item.on_prepaint(move |bounds_, _, _| bounds.set(Some(bounds_)))
                })
        }))
}

pub fn surface(cx: &App) -> Hsla {
    cx.theme().group_box
}

pub fn track(_: &App) -> Div {
    h_flex().gap_1()
}

pub fn tools(_: &App) -> Div {
    h_flex().w_full().min_w_0().flex_shrink_0().gap_2()
}

pub fn solid_play_icon() -> Icon {
    Icon::default().data(include_bytes!("../../assets/play-solid.svg"))
}

pub fn banner_shade() -> Div {
    div().absolute().inset_0().bg(linear_gradient(
        180.,
        linear_color_stop(rgba(0x0d102000), 0.05),
        linear_color_stop(rgba(0x0d1020ec), 1.),
    ))
}

pub fn banner_text() -> Hsla {
    rgb(0xf6f7ff).into()
}
