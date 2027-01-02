// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use gpui_kit::prelude::FluentBuilder as _;

use crate::{
    ActiveTheme, AnyElement, App, FontWeight, Icon, IconName, IntoElement, NoticeColors, Palette,
    ParentElement, RenderOnce, SharedString, Styled, SurfaceLevels, Window, div, h_flex, px, rgb,
    v_flex,
};

#[derive(IntoElement)]
pub struct EmptyState {
    icon: Icon,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    compact: bool,
    framed: bool,
}

pub fn empty_state(
    icon: impl Into<Icon>,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> EmptyState {
    EmptyState {
        icon: icon.into(),
        title: title.into(),
        description: Some(description.into()),
        action: None,
        compact: false,
        framed: false,
    }
}

impl EmptyState {
    pub fn no_description<I: Into<Icon>>(icon: I, title: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            title: title.into(),
            description: None,
            action: None,
            compact: false,
            framed: false,
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn framed(mut self, cx: &App) -> Self {
        self.framed = true;
        let _ = cx;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = v_flex()
            .w_full()
            .items_center()
            .justify_center()
            .text_center()
            .gap_2()
            .py(if self.compact { px(24.) } else { px(44.) })
            .px_6()
            .child(
                self.icon
                    .size(if self.compact { px(24.) } else { px(28.) })
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .when_some(self.description, |state, description| {
                state.child(
                    div()
                        .max_w(px(440.))
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(description),
                )
            })
            .when_some(self.action, |state, action| {
                state.child(h_flex().pt_2().gap_2().child(action))
            });
        if self.framed {
            let surfaces = SurfaceLevels::current(cx);
            div()
                .w_full()
                .rounded_xl()
                .border_1()
                .border_color(surfaces.border)
                .bg(surfaces.card)
                .child(content)
        } else {
            div().w_full().child(content)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Success,
    Warning,
    Danger,
}

impl NoticeKind {
    pub fn colors(self, cx: &App) -> NoticeColors {
        let colors = Palette::active(cx);
        let (foreground, fill) = match self {
            Self::Warning => return crate::warning_notice_colors(cx),
            Self::Info => (
                rgb(colors.accent_text).into(),
                rgb(colors.accent_soft).into(),
            ),
            Self::Success => (cx.theme().success, cx.theme().success.opacity(0.12)),
            Self::Danger => (
                rgb(colors.danger_text).into(),
                cx.theme().danger.opacity(0.12),
            ),
        };
        NoticeColors {
            foreground,
            border: foreground.opacity(0.25),
            fill,
        }
    }
}

#[derive(IntoElement)]
pub struct Notice {
    kind: NoticeKind,
    title: Option<SharedString>,
    message: SharedString,
    icon: Option<Icon>,
    action: Option<AnyElement>,
}

pub fn notice(kind: NoticeKind, message: impl Into<SharedString>) -> Notice {
    Notice {
        kind,
        title: None,
        message: message.into(),
        icon: None,
        action: None,
    }
}

impl Notice {
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for Notice {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = self.kind.colors(cx);
        let icon = self
            .icon
            .or(match self.kind {
                NoticeKind::Warning | NoticeKind::Danger => {
                    Some(Icon::new(IconName::TriangleAlert))
                }
                NoticeKind::Info | NoticeKind::Success => None,
            })
            .map(|icon| icon.size(px(16.)));
        h_flex()
            .w_full()
            .flex_shrink_0()
            .items_start()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(colors.border)
            .bg(colors.fill)
            .text_color(colors.foreground)
            .children(icon)
            .child(
                v_flex()
                    .min_w_0()
                    .flex_1()
                    .gap_1()
                    .text_sm()
                    .when_some(self.title, |body, title| {
                        body.child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    })
                    .child(div().min_w_0().child(self.message)),
            )
            .children(self.action)
    }
}
