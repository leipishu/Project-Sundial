// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use crate::{ActiveTheme, App, BoxShadow, FocusHandle, Window, px, tokens};

pub(crate) fn keyboard_focused(focus: &FocusHandle, window: &Window) -> bool {
    focus.is_focused(window) && window.last_input_was_keyboard()
}

pub(crate) fn ring_shadows(cx: &App) -> Vec<BoxShadow> {
    let band = |color, spread| BoxShadow::new(px(0.), px(0.), color).spread_radius(spread);
    vec![
        band(cx.theme().ring, tokens::FOCUS_WIDTH * 2.),
        band(cx.theme().background, tokens::FOCUS_WIDTH),
    ]
}

pub(crate) fn soft_ring_shadows(cx: &App) -> Vec<BoxShadow> {
    let band = |color, spread| BoxShadow::new(px(0.), px(0.), color).spread_radius(spread);
    vec![band(
        cx.theme().ring.opacity(tokens::FOCUS_SOFT_OPACITY),
        tokens::FOCUS_WIDTH,
    )]
}
