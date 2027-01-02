// SPDX-FileCopyrightText: 2026-2027 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::rc::Rc;

use axlauncher_core::desktop::content_catalog::{ProjectKind, Provider, SearchScope};
use axlauncher_ui::prelude::*;
use axlauncher_ui::{
    Anchor, AnyElement, App, Context, DesignIcon, Disableable, ElementId, Entity, FontWeight,
    IndexPath, IntoElement, PageLayout, Pixels, QuietMenu, QuietMenuItem, SelectEvent, SelectItem,
    SelectState, SharedString, Window, drawer_icon_button, kind_tabs, px, quiet_dropdown,
    text_kind_tab,
};

use super::presentation::{CONTROL_HEIGHT, CONTROL_TEXT};
use super::project_labels::{kind_icon, kind_label};
use super::{Discover, tr};

const PRIMARY_KINDS: [ProjectKind; 5] = [
    ProjectKind::Modpack,
    ProjectKind::Mod,
    ProjectKind::ResourcePack,
    ProjectKind::Shader,
    ProjectKind::DataPack,
];
const KIND_GAP: Pixels = px(6.);
const KIND_PADDING: Pixels = px(28.);
const KIND_MORE_WIDTH: Pixels = px(36.);

type KindSelection = dyn Fn(&ProjectKind, &mut Window, &mut App);

pub(super) type KindPicker = Entity<SelectState<Vec<KindOption>>>;

#[derive(Clone)]
pub(super) struct KindOption(ProjectKind, &'static str);

impl SelectItem for KindOption {
    type Value = ProjectKind;

    fn title(&self) -> SharedString {
        self.1.into()
    }

    fn value(&self) -> &Self::Value {
        &self.0
    }
}

impl Discover {
    pub(super) fn new_kind_picker(
        scope: SearchScope,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> KindPicker {
        let options = kind_options(scope, cx);
        let default = options
            .iter()
            .position(|option| option.0 == ProjectKind::Modpack)
            .map(IndexPath::new);
        let picker = cx.new(|cx| SelectState::new(options, default, window, cx));
        cx.subscribe_in(&picker, window, Self::kind_confirmed)
            .detach();
        picker
    }

    pub(crate) fn refresh_kind_picker(&self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let options = kind_options(self.scope, cx);
        let selected = self.kind(cx);
        let selected = options
            .iter()
            .find(|option| option.0 == selected)
            .map_or(ProjectKind::Modpack, |option| option.0);
        self.kind_picker.update(cx, |picker, cx| {
            picker.set_items(options, window, cx);
            picker.set_selected_value(&selected, window, cx);
        });
    }

    pub(super) fn kind(&self, cx: &App) -> ProjectKind {
        self.kind_picker
            .read(cx)
            .selected_value()
            .copied()
            .unwrap_or(ProjectKind::Modpack)
    }

    pub(super) fn toolbar_kind(&self, cx: &App) -> ProjectKind {
        self.target()
            .and_then(|(destination, _)| ProjectKind::for_resource(*destination))
            .unwrap_or_else(|| self.kind(cx))
    }

    pub(super) fn kind_index(&self, cx: &App) -> usize {
        if let Some(index) = self.destination_index() {
            return index;
        }
        let selected = self.kind(cx);
        ordered_kinds(self.scope)
            .position(|kind| kind == selected)
            .unwrap_or_default()
    }

    pub(super) fn select_kind(
        &mut self,
        kind: ProjectKind,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.kind(cx) == kind {
            return;
        }
        self.kind_picker.update(cx, |picker, cx| {
            picker.set_selected_value(&kind, window, cx);
        });
        self.clear_results(cx);
        self.submit(window, cx);
    }

    fn kind_confirmed(
        &mut self,
        _: &KindPicker,
        event: &SelectEvent<Vec<KindOption>>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let SelectEvent::Confirm(Some(_)) = event else {
            return;
        };
        self.clear_results(cx);
        self.submit(window, cx);
    }

    pub(super) fn render_kinds(&self, window: &Window, cx: &Context<'_, Self>) -> AnyElement {
        if let Some(destinations) = self.render_destinations(cx) {
            return destinations;
        }
        let selected = self.kind(cx);
        let disabled = self.scope == SearchScope::Only(Provider::BbsMc);
        let ordered: Vec<_> = ordered_kinds(self.scope)
            .map(|kind| (kind, kind_label(kind, cx)))
            .collect();
        let widths: Vec<Pixels> = ordered
            .iter()
            .map(|(_, label)| label_width(label, window) + KIND_PADDING)
            .collect();
        let width = PageLayout::new(window, cx).content_width();
        let visible = fit_kinds(&widths, selected, &ordered, width);
        let more: Vec<_> = ordered
            .iter()
            .enumerate()
            .filter_map(|(index, (kind, _))| (!visible.contains(&index)).then_some(*kind))
            .collect();
        let tabs = visible.into_iter().map(|index| {
            let (kind, label) = ordered[index];
            let active = kind == selected;
            let id = ElementId::Name(format!("catalog-kind-{}", kind_slug(kind)).into());
            let button = text_kind_tab(id, label, active, cx)
                .accessibility_label(label)
                .disabled(disabled)
                .on_click(
                    cx.listener(move |view, _, window, cx| view.select_kind(kind, window, cx)),
                );
            (active, button.into_any_element())
        });
        let overflow = (!more.is_empty()).then(|| (false, self.more_kinds(more, selected, cx)));
        kind_tabs("catalog-kind", tabs.chain(overflow), cx)
    }

    fn more_kinds(
        &self,
        kinds: Vec<ProjectKind>,
        selected: ProjectKind,
        cx: &Context<'_, Self>,
    ) -> AnyElement {
        let label = tr(cx, "discover.kind.more");
        let select: Rc<KindSelection> = Rc::new(cx.listener(Self::choose_kind));
        let trigger = drawer_icon_button("catalog-kind-more", DesignIcon::Ellipsis, label, cx)
            .size(CONTROL_HEIGHT)
            .rounded(axlauncher_ui::CONTROL_RADIUS);
        quiet_dropdown(trigger, Anchor::TopLeft, false, move |menu, _, cx| {
            kinds_menu(menu, &kinds, selected, &select, cx)
        })
    }

    fn choose_kind(&mut self, kind: &ProjectKind, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.select_kind(*kind, window, cx);
    }
}

fn ordered_kinds(scope: SearchScope) -> impl Iterator<Item = ProjectKind> {
    PRIMARY_KINDS
        .into_iter()
        .filter(move |kind| ProjectKind::for_scope(scope).any(|available| available == *kind))
        .chain(ProjectKind::for_scope(scope).filter(|kind| !PRIMARY_KINDS.contains(kind)))
}

fn label_width(label: &str, window: &Window) -> Pixels {
    let mut style = window.text_style();
    style.font_weight = FontWeight::BOLD;
    let run = style.to_run(label.len());
    window
        .text_system()
        .shape_line(label.to_owned().into(), CONTROL_TEXT, &[run], None)
        .width
        .ceil()
}

fn row_width(widths: &[Pixels], visible: &[usize], more: bool) -> Pixels {
    let mut total = Pixels::ZERO;
    let mut count = 0;
    for index in visible {
        if count > 0 {
            total += KIND_GAP;
        }
        total += widths[*index];
        count += 1;
    }
    if more {
        if count > 0 {
            total += KIND_GAP;
        }
        total += KIND_MORE_WIDTH;
    }
    total
}

fn fit_kinds(
    widths: &[Pixels],
    selected: ProjectKind,
    ordered: &[(ProjectKind, &'static str)],
    width: Pixels,
) -> Vec<usize> {
    let all: Vec<usize> = (0..ordered.len()).collect();
    let mut visible = if row_width(widths, &all, false) <= width {
        all
    } else {
        (0..ordered.len())
            .rev()
            .map(|count| (0..count).collect::<Vec<_>>())
            .find(|prefix| row_width(widths, prefix, true) <= width)
            .unwrap_or_default()
    };
    let Some(selected_index) = ordered.iter().position(|(kind, _)| *kind == selected) else {
        return visible;
    };
    if visible.contains(&selected_index) {
        return visible;
    }
    loop {
        let mut candidate = visible.clone();
        candidate.push(selected_index);
        let hidden = ordered.len() - candidate.len();
        if row_width(widths, &candidate, hidden > 0) <= width || candidate.len() == 1 {
            return candidate;
        }
        if visible.pop().is_none() {
            return candidate;
        }
    }
}

fn kind_options(scope: SearchScope, cx: &App) -> Vec<KindOption> {
    ProjectKind::for_scope(scope)
        .map(|kind| KindOption(kind, kind_label(kind, cx)))
        .collect()
}

fn kind_slug(kind: ProjectKind) -> &'static str {
    match kind {
        ProjectKind::Mod => "mod",
        ProjectKind::Modpack => "modpack",
        ProjectKind::ResourcePack => "resource-pack",
        ProjectKind::Shader => "shader",
        ProjectKind::DataPack => "data-pack",
        ProjectKind::Plugin => "plugin",
        ProjectKind::World => "world",
        ProjectKind::Customization => "customization",
        ProjectKind::AddOn => "add-on",
    }
}

fn kinds_menu(
    mut menu: QuietMenu,
    kinds: &[ProjectKind],
    selected: ProjectKind,
    select: &Rc<KindSelection>,
    cx: &App,
) -> QuietMenu {
    for kind in kinds.iter().copied() {
        let select = select.clone();
        menu = menu.item(
            QuietMenuItem::new(kind_label(kind, cx))
                .icon(kind_icon(kind))
                .checked(kind == selected)
                .on_click(move |window, cx| select(&kind, window, cx)),
        );
    }
    menu
}
