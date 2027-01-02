// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::UpgradeEditor;
use crate::i18n::tr;
use axlauncher_core::desktop::data::GameSelection;
use axlauncher_ui::prelude::*;
use axlauncher_ui::{
    ActiveTheme, App, DesignIcon, Div, FontWeight, Icon, Notice, NoticeKind, div, h_flex, library,
    px, v_flex,
};

impl UpgradeEditor {
    pub(super) fn versions(&self, target: &GameSelection, cx: &App) -> Div {
        h_flex()
            .gap_3()
            .w_full()
            .flex_shrink_0()
            .rounded(px(14.))
            .p_3()
            .bg(library::surface(cx))
            .child(version("upgrade.current", &self.current, cx))
            .child(
                Icon::new(DesignIcon::ArrowRight)
                    .size(px(18.))
                    .text_color(cx.theme().muted_foreground),
            )
            .child(version("upgrade.target", target, cx))
    }
}
fn version(key: &'static str, game: &GameSelection, cx: &App) -> Div {
    let text = target_label(game, cx);
    v_flex()
        .min_w_0()
        .flex_1()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(tr(cx, key)),
        )
        .child(
            div()
                .id(key)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .truncate()
                .child(text.clone())
                .tooltip(move |window, cx| axlauncher_ui::quiet_tooltip(text.clone(), window, cx)),
        )
}

pub(super) fn target_label(game: &GameSelection, cx: &App) -> String {
    let version = game.minecraft();
    let Some((kind, build)) = game.loader() else {
        return format!("{version} · {}", tr(cx, "instances.create.loader.vanilla"));
    };
    let loader = super::super::loader_label(kind);
    let build = build.unwrap_or_else(|| tr(cx, "instances.create.loader.automatic"));
    format!("{version} · {loader} {build}")
}

pub(super) fn notice(message: String, error: bool) -> Notice {
    let kind = if error {
        NoticeKind::Danger
    } else {
        NoticeKind::Warning
    };
    axlauncher_ui::notice(kind, message)
}
