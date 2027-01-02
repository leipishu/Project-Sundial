// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

#[test]
fn the_selection_capsule_is_a_rounded_bar_around_a_shorter_next_step() {
    assert_eq!((CAPSULE_HEIGHT, CAPSULE_RADIUS), (px(64.), px(10.)));
    assert_eq!((NEXT_HEIGHT, NEXT_RADIUS), (px(40.), px(10.)));
    assert!(CAPSULE_RADIUS < CAPSULE_HEIGHT / 2.);
    assert!(NEXT_HEIGHT < CAPSULE_HEIGHT);
}
