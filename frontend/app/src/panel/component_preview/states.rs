// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use axlauncher_ui::prelude::*;
use axlauncher_ui::{
    App, Icon, IconName, IntoElement, NoticeKind, empty_state, h_flex, notice, v_flex,
};

use super::tr;

pub(super) fn render_states(cx: &App) -> impl IntoElement + use<> {
    let title = tr(cx, "component-preview.empty-title");
    let description = tr(cx, "component-preview.empty-description");
    v_flex().gap_3().child(
        h_flex()
            .gap_3()
            .flex_wrap()
            .child(
                v_flex().flex_1().min_w(px(280.)).child(
                    empty_state(
                        Icon::new(IconName::FileText),
                        title.clone(),
                        description.clone(),
                    )
                    .compact()
                    .framed(cx),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(320.))
                    .gap_2()
                    .child(notice(
                        NoticeKind::Info,
                        tr(cx, "component-preview.notice-info"),
                    ))
                    .child(notice(
                        NoticeKind::Success,
                        tr(cx, "component-preview.notice-success"),
                    ))
                    .child(notice(
                        NoticeKind::Warning,
                        tr(cx, "component-preview.notice-warning"),
                    ))
                    .child(notice(
                        NoticeKind::Danger,
                        tr(cx, "component-preview.notice-danger"),
                    )),
            ),
    )
}
