use crate::{
    AgentChatSettings, AgentKind,
    agent_chat_settings::AgentChatControlPlacement,
    chat_style::{hairline, ink, popover_card, selected_row, ui},
    session::{AgentSession, AgentStore, ChatListPrefs, RunSettings},
};
use agent_harness::{Model, ModelOption, PermissionMode, ReasoningLevel, view};
use editor::Editor;
use gpui::{
    AnyElement, App, Context, DismissEvent, Div, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, Hsla, IntoElement, ParentElement, Render, SharedString, Stateful, Styled,
    Subscription, Svg, TextStyleRefinement, Transformation, Window, div, hsla, point, px, radians,
    rgb, svg,
};
use i18n::t;
use settings::Settings as _;
use theme::ActiveTheme as _;
use ui::{Icon, IconName, Switch, ToggleState, Tooltip, prelude::*};

const MODEL_MENU_WIDTH: f32 = 280.;
const MODELS_ONLY_WIDTH: f32 = 260.;
const EFFORT_MENU_WIDTH: f32 = 112.;
const OPTIONS_MENU_WIDTH: f32 = 260.;
const PERMISSIONS_MENU_WIDTH: f32 = 280.;
const MENU_ITEM_RADIUS: f32 = 7.;
const SMALL_ITEM_RADIUS: f32 = 6.;
const SETTING_ROW_HEIGHT: f32 = 30.;
const LIST_MAX_HEIGHT: f32 = 236.;
const SEARCH_MIN_MODELS: usize = 7;
const MAX_SEGMENTED_CHOICES: usize = 3;
const SEGMENT_INSET: f32 = 2.;
const DOT_STEP: f32 = 14.;
const CLAUDE_BRAND: u32 = 0xD97757;
const EFFORT_OPTION_IDS: [&str; 3] = ["effort", "reasoning", "reasoning_effort"];

pub(crate) fn agent_icon(kind: AgentKind) -> Icon {
    match kind {
        AgentKind::Claude => {
            Icon::new(IconName::AgentClaude).color(Color::Custom(rgb(CLAUDE_BRAND).into()))
        }
        AgentKind::Codex => Icon::new(IconName::AgentCodex),
        AgentKind::Opencode => Icon::new(IconName::AgentOpencode),
        AgentKind::Antigravity => Icon::new(IconName::AgentAntigravity),
    }
}

fn agent_icon_name(kind: AgentKind) -> IconName {
    match kind {
        AgentKind::Claude => IconName::AgentClaude,
        AgentKind::Codex => IconName::AgentCodex,
        AgentKind::Opencode => IconName::AgentOpencode,
        AgentKind::Antigravity => IconName::AgentAntigravity,
    }
}

fn brand_tint(kind: AgentKind) -> Option<Hsla> {
    match kind {
        AgentKind::Claude => Some(rgb(CLAUDE_BRAND).into()),
        AgentKind::Codex | AgentKind::Opencode | AgentKind::Antigravity => None,
    }
}

pub(crate) fn glyph(name: IconName, size: f32, color: Hsla) -> Svg {
    svg()
        .path(name.path())
        .size(px(size))
        .flex_none()
        .text_color(color)
}

pub(crate) fn brand_glyph(kind: AgentKind, size: f32, untinted: Hsla) -> Svg {
    glyph(
        agent_icon_name(kind),
        size,
        brand_tint(kind).unwrap_or(untinted),
    )
}

fn back_glyph(size: f32, color: Hsla) -> Svg {
    glyph(IconName::AgentArrowRight, size, color)
        .with_transformation(Transformation::rotate(radians(std::f32::consts::PI)))
}

pub(crate) fn permission_color(mode: PermissionMode, resting: Hsla, cx: &App) -> Hsla {
    if mode == PermissionMode::FullAccess {
        cx.theme().status().error
    } else {
        resting
    }
}

fn menu_row(id: impl Into<ElementId>, cx: &App) -> Stateful<Div> {
    let text = cx.theme().colors().text;
    let hover = selected_row(cx);
    h_flex()
        .id(id)
        .gap(px(8.))
        .px(px(8.))
        .py(px(5.))
        .rounded(px(MENU_ITEM_RADIUS))
        .text_size(ui(13.))
        .cursor_pointer()
        .text_color(text.opacity(0.9))
        .hover(move |style| style.bg(hover).text_color(text))
}

fn selected_ring(cx: &App) -> Vec<gpui::BoxShadow> {
    let color = if cx.theme().appearance.is_light() {
        hsla(0., 0., 0., 0.07)
    } else {
        hairline(0.09, cx)
    };
    vec![gpui::BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
        inset: true,
    }]
}

fn menu_head(label: SharedString, cx: &App) -> Div {
    h_flex()
        .h(px(26.))
        .px(px(8.))
        .gap(px(6.))
        .text_size(ui(11.))
        .text_color(cx.theme().colors().text_muted)
        .child(div().flex_1().min_w_0().truncate().child(label))
}

fn divider(cx: &App) -> Div {
    div()
        .h(px(1.))
        .my(px(4.))
        .flex_none()
        .bg(hairline(0.08, cx))
}

fn check_slot(selected: bool, cx: &App) -> Div {
    div().w(px(12.)).flex_none().when(selected, |this| {
        this.child(glyph(
            IconName::AgentCheck,
            12.,
            cx.theme().colors().text_muted,
        ))
    })
}

fn empty_list_note(copy: SharedString, cx: &App) -> AnyElement {
    div()
        .px(px(8.))
        .py(px(16.))
        .text_size(ui(12.))
        .text_color(cx.theme().colors().text_muted)
        .text_center()
        .child(copy)
        .into_any_element()
}

fn next_choice(option: &ModelOption, current: &str) -> Option<String> {
    option
        .choices
        .iter()
        .position(|choice| choice.id == current)
        .and_then(|index| option.choices.get((index + 1) % option.choices.len()))
        .or_else(|| option.choices.first())
        .map(|choice| choice.id.clone())
}

fn is_switch(option: &ModelOption) -> bool {
    let ids: Vec<&str> = option
        .choices
        .iter()
        .map(|choice| choice.id.as_str())
        .collect();
    ids == ["off", "on"]
}

pub(crate) struct Selection {
    pub model: Option<Model>,
    pub reasoning: Option<ReasoningLevel>,
    pub options: serde_json::Map<String, serde_json::Value>,
}

/// An on/off model option shown as a switch: its id and the choices that turn it on and off.
pub(crate) struct Toggle {
    pub option_id: String,
    pub on: String,
    pub off: String,
    pub is_on: bool,
}

impl Toggle {
    pub fn flipped(&self) -> String {
        if self.is_on {
            self.off.clone()
        } else {
            self.on.clone()
        }
    }
}

impl Selection {
    pub fn resolve(models: &[Model], settings: &RunSettings) -> Self {
        let model = view::selected_catalog_model(models, settings.model.as_deref()).cloned();
        let reasoning = model
            .as_ref()
            .and_then(|model| view::clamp_reasoning(settings.reasoning, &model.reasoning_levels));
        let options = model
            .as_ref()
            .map(|model| view::offered_options(model, settings.options.clone()))
            .unwrap_or_default();
        Self {
            model,
            reasoning,
            options,
        }
    }

    pub fn model_label(&self, settings: &RunSettings, kind: AgentKind) -> SharedString {
        match (&self.model, &settings.model) {
            (Some(model), _) => model.label.clone().into(),
            (None, Some(id)) => id.clone().into(),
            (None, None) => kind.label().into(),
        }
    }

    pub fn choice<'a>(&'a self, option: &'a ModelOption) -> &'a str {
        self.options
            .get(&option.id)
            .and_then(|choice| choice.as_str())
            .unwrap_or(&option.default_choice)
    }

    pub fn ladder(&self) -> Vec<ReasoningLevel> {
        self.model
            .as_ref()
            .map(|model| model.reasoning_levels.clone())
            .unwrap_or_default()
    }

    pub fn fast(&self) -> Option<Toggle> {
        let model = self.model.as_ref()?;
        model.options.iter().find_map(|option| {
            let (on, off) = view::fast_mode_values(option)?;
            Some(Toggle {
                option_id: option.id.clone(),
                on: on.to_string(),
                off: off.to_string(),
                is_on: self.choice(option) == on,
            })
        })
    }

    pub fn fast_on(&self) -> bool {
        self.fast().is_some_and(|toggle| toggle.is_on)
    }

    pub fn ultracode(&self) -> Option<Toggle> {
        let option = self
            .model
            .as_ref()?
            .options
            .iter()
            .find(|option| option.id == view::ULTRACODE_OPTION)?;
        Some(Toggle {
            option_id: option.id.clone(),
            on: "on".into(),
            off: "off".into(),
            is_on: self.choice(option) == "on",
        })
    }

    /// Options without a control of their own: not effort, fast mode or Ultracode.
    pub fn other_options(&self) -> Vec<ModelOption> {
        let fast_id = self.fast().map(|toggle| toggle.option_id);
        self.model
            .iter()
            .flat_map(|model| model.options.iter())
            .filter(|option| {
                !option.choices.is_empty()
                    && Some(&option.id) != fast_id.as_ref()
                    && option.id != view::ULTRACODE_OPTION
                    && !EFFORT_OPTION_IDS.contains(&option.id.as_str())
            })
            .cloned()
            .collect()
    }

    pub fn option_value(&self, option: &ModelOption) -> SharedString {
        let current = self.choice(option);
        option
            .choices
            .iter()
            .find(|choice| choice.id == current)
            .map(|choice| choice.label.clone())
            .unwrap_or_else(|| current.to_string())
            .into()
    }
}

/// Which control a picker popover shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PickerMenu {
    /// The model list, plus every control the settings put in the menu.
    Model,
    Effort,
    Options,
    Permissions,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModelTab {
    Favorites,
    All,
}

pub struct ModelPicker {
    session: Entity<AgentSession>,
    store: Entity<AgentStore>,
    menu: PickerMenu,
    showing_permissions: bool,
    tab: Option<ModelTab>,
    search: Entity<Editor>,
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl ModelPicker {
    pub(crate) fn new(
        session: Entity<AgentSession>,
        store: Entity<AgentStore>,
        menu: PickerMenu,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| {
            let mut editor = Editor::single_line(window, cx);
            editor.set_placeholder_text(&t!("Search models…"), window, cx);
            editor.set_text_style_refinement(TextStyleRefinement {
                font_size: Some(ui(12.5).into()),
                ..Default::default()
            });
            editor
        });
        let kind = session.read(cx).kind();
        store.update(cx, |store, cx| store.ensure_models(kind, cx));
        let focus_handle = cx.focus_handle();
        let subscriptions = vec![
            cx.observe(&session, |_, _, cx| cx.notify()),
            cx.observe(&store, |_, _, cx| cx.notify()),
            cx.observe(&search, |_, _, cx| cx.notify()),
            cx.on_focus_out(&focus_handle, window, |_, _, _, cx| cx.emit(DismissEvent)),
        ];
        Self {
            session,
            store,
            menu,
            showing_permissions: false,
            tab: None,
            search,
            focus_handle,
            _subscriptions: subscriptions,
        }
    }

    fn update_settings(&self, cx: &mut Context<Self>, change: impl FnOnce(&mut RunSettings)) {
        self.session
            .update(cx, |session, cx| session.update_settings(change, cx));
    }

    /// Whether the model menu holds more than the model list, so it stays open after a pick.
    fn model_menu_has_controls(&self, selection: &Selection, cx: &App) -> bool {
        let controls = AgentChatSettings::get_global(cx).composer_controls;
        let in_menu = |placement| placement == AgentChatControlPlacement::Menu;
        (in_menu(controls.effort) && !selection.ladder().is_empty())
            || (in_menu(controls.ultracode) && selection.ultracode().is_some())
            || (in_menu(controls.fast_mode) && selection.fast().is_some())
            || (in_menu(controls.model_options) && !selection.other_options().is_empty())
            || in_menu(controls.permission_mode)
    }

    fn pick_model(&mut self, model: Model, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        if let Some(previous) = session.settings().model.clone() {
            let kind = session.kind();
            self.store.update(cx, |store, _| {
                store.remember_unlisted_model(kind, &previous)
            });
        }
        self.update_settings(cx, |settings| {
            settings.reasoning = view::clamp_reasoning(settings.reasoning, &model.reasoning_levels);
            settings.options = view::offered_options(&model, std::mem::take(&mut settings.options));
            settings.model = Some(model.id.clone());
        });
        self.search
            .update(cx, |editor, cx| editor.clear(window, cx));
        let session = self.session.read(cx);
        let models = self
            .store
            .read(cx)
            .picker_models(session.kind(), session.settings().model.as_deref());
        let selection = Selection::resolve(&models, session.settings());
        if self.model_menu_has_controls(&selection, cx) {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        } else {
            cx.emit(DismissEvent);
        }
    }

    fn pick_option(&self, option_id: String, choice: String, cx: &mut Context<Self>) {
        self.update_settings(cx, |settings| {
            settings
                .options
                .insert(option_id, serde_json::Value::String(choice));
        });
    }

    fn pick_effort(&self, level: ReasoningLevel, cx: &mut Context<Self>) {
        self.update_settings(cx, |settings| settings.reasoning = Some(level));
        if self.menu == PickerMenu::Effort {
            cx.emit(DismissEvent);
        }
    }

    fn pick_permission(&mut self, mode: PermissionMode, cx: &mut Context<Self>) {
        self.update_settings(cx, |settings| settings.permission = mode);
        if self.menu == PickerMenu::Permissions {
            cx.emit(DismissEvent);
        } else {
            self.showing_permissions = false;
            cx.notify();
        }
    }

    fn show_tab(&mut self, tab: ModelTab, window: &mut Window, cx: &mut Context<Self>) {
        self.tab = Some(tab);
        self.search
            .update(cx, |editor, cx| editor.clear(window, cx));
        cx.notify();
    }

    fn toggle_favorite(&self, kind: AgentKind, model_id: &str, cx: &mut Context<Self>) {
        let key = ChatListPrefs::favorite_key(kind, model_id);
        self.store.update(cx, |store, cx| {
            store.update_list_prefs(
                |prefs| {
                    if let Some(position) = prefs.favorite_models.iter().position(|id| *id == key) {
                        prefs.favorite_models.remove(position);
                    } else {
                        prefs.favorite_models.push(key);
                    }
                },
                cx,
            )
        });
    }

    fn visible_models(
        &self,
        kind: AgentKind,
        models: &[Model],
        favorites_only: bool,
        cx: &Context<Self>,
    ) -> Vec<Model> {
        let prefs = self.store.read(cx).list_prefs().clone();
        let query = self.search.read(cx).text(cx).trim().to_lowercase();
        models
            .iter()
            .filter(|model| !favorites_only || prefs.is_favorite(kind, &model.id))
            .filter(|model| {
                query.is_empty()
                    || model.label.to_lowercase().contains(&query)
                    || model.id.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    fn render_tab(
        &self,
        id: &'static str,
        tab: ModelTab,
        current: ModelTab,
        icon: Svg,
        label: SharedString,
        tooltip: SharedString,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let colors = cx.theme().colors();
        let selected = tab == current;
        h_flex()
            .id(id)
            .h(px(20.))
            .px(px(7.))
            .gap(px(4.))
            .rounded(px(SMALL_ITEM_RADIUS - SEGMENT_INSET))
            .text_size(ui(11.5))
            .cursor_pointer()
            .tooltip(Tooltip::text(tooltip))
            .map(|this| {
                if selected {
                    this.bg(selected_row(cx))
                        .shadow(selected_ring(cx))
                        .text_color(colors.text)
                } else {
                    this.text_color(colors.text_muted)
                        .hover(|style| style.text_color(colors.text))
                }
            })
            .child(icon)
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| this.show_tab(tab, window, cx)))
    }

    fn render_model_row(
        &self,
        kind: AgentKind,
        model: Model,
        is_selected: bool,
        is_favorite: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let colors = cx.theme().colors();
        let group: SharedString = format!("picker-row-{}", model.id).into();
        let star_id = model.id.clone();
        let star = div()
            .id(SharedString::from(format!("picker-star-{}", model.id)))
            .flex_none()
            .size(px(22.))
            .rounded(px(SMALL_ITEM_RADIUS))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(ink(0.08, cx)))
            .when(!is_favorite, |this| this.visible_on_hover(group.clone()))
            .tooltip(Tooltip::text(if is_favorite {
                t!("Remove from favorites")
            } else {
                t!("Add to favorites")
            }))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_favorite(kind, &star_id, cx)
            }))
            .child(glyph(
                if is_favorite {
                    IconName::AgentStarFilled
                } else {
                    IconName::AgentStar
                },
                13.,
                if is_favorite {
                    cx.theme().status().warning
                } else {
                    colors.text_muted
                },
            ));
        menu_row(group.clone(), cx)
            .group(group)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(ui(12.5))
                            .text_color(colors.text)
                            .child(model.label.clone()),
                    )
                    .when_some(model.description.clone(), |this, description| {
                        this.child(
                            div()
                                .truncate()
                                .text_size(ui(11.))
                                .text_color(colors.text_muted)
                                .child(description),
                        )
                    }),
            )
            .child(star)
            .child(check_slot(is_selected, cx))
            .on_click(
                cx.listener(move |this, _, window, cx| this.pick_model(model.clone(), window, cx)),
            )
            .into_any_element()
    }

    fn render_model_list(
        &self,
        kind: AgentKind,
        models: &[Model],
        selection: &Selection,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let colors = cx.theme().colors();
        let prefs = self.store.read(cx).list_prefs().clone();
        let favorite_count = models
            .iter()
            .filter(|model| prefs.is_favorite(kind, &model.id))
            .count();
        let tab = self.tab.unwrap_or(if favorite_count > 0 {
            ModelTab::Favorites
        } else {
            ModelTab::All
        });
        let favorites_only = tab == ModelTab::Favorites;
        let searching = tab == ModelTab::All && models.len() >= SEARCH_MIN_MODELS;
        let selected_id = selection.model.as_ref().map(|model| model.id.clone());
        let visible = self.visible_models(kind, models, favorites_only, cx);
        let rows: Vec<AnyElement> = if visible.is_empty() {
            let query_empty = self.search.read(cx).text(cx).trim().is_empty();
            vec![empty_list_note(
                if favorites_only && query_empty {
                    t!("No starred models yet – hit a row's star")
                } else {
                    t!("No models found")
                },
                cx,
            )]
        } else {
            visible
                .into_iter()
                .map(|model| {
                    let is_selected = selected_id.as_deref() == Some(model.id.as_str());
                    let is_favorite = prefs.is_favorite(kind, &model.id);
                    self.render_model_row(kind, model, is_selected, is_favorite, cx)
                })
                .collect()
        };
        v_flex()
            .child(
                menu_head(t!("Model"), cx).pr(px(SEGMENT_INSET)).child(
                    h_flex()
                        .flex_none()
                        .p(px(SEGMENT_INSET))
                        .gap(px(SEGMENT_INSET))
                        .rounded(px(SMALL_ITEM_RADIUS))
                        .bg(ink(0.05, cx))
                        .child(self.render_tab(
                            "picker-tab-favorites",
                            ModelTab::Favorites,
                            tab,
                            glyph(IconName::AgentStarFilled, 11., colors.text_muted),
                            favorite_count.to_string().into(),
                            t!("Favorites"),
                            cx,
                        ))
                        .child(self.render_tab(
                            "picker-tab-all",
                            ModelTab::All,
                            tab,
                            brand_glyph(kind, 11., colors.text_muted),
                            format!("{} {}", t!("All"), models.len()).into(),
                            kind.label().into(),
                            cx,
                        )),
                ),
            )
            .when(searching, |this| {
                this.child(
                    h_flex()
                        .mx(px(4.))
                        .mb(px(4.))
                        .px(px(8.))
                        .h(px(28.))
                        .gap(px(8.))
                        .rounded(px(MENU_ITEM_RADIUS))
                        .bg(ink(0.04, cx))
                        .border_1()
                        .border_color(hairline(0.07, cx))
                        .child(glyph(IconName::AgentMagnifer, 13., colors.text_muted))
                        .child(div().flex_1().min_w_0().child(self.search.clone())),
                )
            })
            .child(
                v_flex()
                    .id("picker-model-rows")
                    .max_h(px(LIST_MAX_HEIGHT))
                    .overflow_y_scroll()
                    .children(rows),
            )
    }

    fn render_effort_dots(
        &self,
        ladder: &[ReasoningLevel],
        selected_index: usize,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let colors = cx.theme().colors();
        let surface = colors.elevated_surface_background;
        let count = ladder.len() as f32;
        div()
            .relative()
            .flex_none()
            .h(px(16.))
            .w(px(DOT_STEP * count))
            .child(
                div()
                    .absolute()
                    .left(px(DOT_STEP / 2.))
                    .right(px(DOT_STEP / 2.))
                    .top(px(7.5))
                    .h(px(1.))
                    .bg(colors.border),
            )
            .child(
                div()
                    .absolute()
                    .left(px(DOT_STEP / 2.))
                    .top(px(7.))
                    .h(px(2.))
                    .w(px(DOT_STEP * selected_index as f32))
                    .rounded(px(1.))
                    .bg(colors.text_muted),
            )
            .children(ladder.iter().enumerate().map(|(index, level)| {
                let level = *level;
                let dot = if index == selected_index {
                    div()
                        .size(px(10.))
                        .rounded_full()
                        .bg(colors.text)
                        .border_2()
                        .border_color(surface)
                } else {
                    div()
                        .size(px(6.))
                        .rounded_full()
                        .bg(if index < selected_index {
                            colors.text_muted
                        } else {
                            colors.border
                        })
                };
                div()
                    .id(("effort-dot", index))
                    .absolute()
                    .top_0()
                    .left(px(DOT_STEP * index as f32))
                    .w(px(DOT_STEP))
                    .h(px(16.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(Tooltip::text(view::reasoning_label(level)))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_effort(level, cx)))
                    .child(dot)
            }))
    }

    fn render_effort_row(&self, selection: &Selection, cx: &Context<Self>) -> Option<AnyElement> {
        let ladder = selection.ladder();
        let selected_index = selection
            .reasoning
            .and_then(|level| ladder.iter().position(|candidate| *candidate == level))?;
        let level = ladder.get(selected_index).copied()?;
        Some(
            setting_row(cx)
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(6.))
                        .child(t!("Effort"))
                        .child(
                            div()
                                .text_size(ui(12.))
                                .text_color(cx.theme().colors().text_muted)
                                .child(view::reasoning_label(level)),
                        ),
                )
                .child(self.render_effort_dots(&ladder, selected_index, cx))
                .into_any_element(),
        )
    }

    fn render_switch_row(
        &self,
        id: &'static str,
        label: SharedString,
        toggle: Toggle,
        cx: &Context<Self>,
    ) -> AnyElement {
        let picker = cx.weak_entity();
        let next = toggle.flipped();
        let option_id = toggle.option_id.clone();
        setting_row(cx)
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(
                Switch::new(id, ToggleState::from(toggle.is_on)).on_click(move |_, _, cx| {
                    let (option_id, next) = (option_id.clone(), next.clone());
                    picker
                        .update(cx, |picker, cx| picker.pick_option(option_id, next, cx))
                        .ok();
                }),
            )
            .into_any_element()
    }

    fn render_option_row(
        &self,
        selection: &Selection,
        option: &ModelOption,
        cx: &Context<Self>,
    ) -> AnyElement {
        let current = selection.choice(option).to_string();
        if is_switch(option) {
            let id = SharedString::from(format!("picker-option-{}", option.id));
            let picker = cx.weak_entity();
            let option_id = option.id.clone();
            let next = if current == "on" { "off" } else { "on" };
            return setting_row(cx)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(option.label.clone()),
                )
                .child(
                    Switch::new(id, ToggleState::from(current == "on")).on_click(
                        move |_, _, cx| {
                            let option_id = option_id.clone();
                            picker
                                .update(cx, |picker, cx| {
                                    picker.pick_option(option_id, next.to_string(), cx)
                                })
                                .ok();
                        },
                    ),
                )
                .into_any_element();
        }
        let colors = cx.theme().colors();
        if option.choices.len() <= MAX_SEGMENTED_CHOICES {
            let wash = selected_row(cx);
            let ring = selected_ring(cx);
            return setting_row(cx)
                .pr(px(SEGMENT_INSET))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(option.label.clone()),
                )
                .child(
                    h_flex()
                        .flex_none()
                        .p(px(SEGMENT_INSET))
                        .gap(px(SEGMENT_INSET))
                        .rounded(px(SMALL_ITEM_RADIUS))
                        .bg(ink(0.05, cx))
                        .children(option.choices.iter().map(|choice| {
                            let selected = choice.id == current;
                            let option_id = option.id.clone();
                            let choice_id = choice.id.clone();
                            div()
                                .id(SharedString::from(format!(
                                    "picker-choice-{}-{}",
                                    option.id, choice.id
                                )))
                                .h(px(20.))
                                .px(px(7.))
                                .flex()
                                .items_center()
                                .rounded(px(SMALL_ITEM_RADIUS - SEGMENT_INSET))
                                .text_size(ui(11.5))
                                .cursor_pointer()
                                .map(|this| {
                                    if selected {
                                        this.bg(wash).text_color(colors.text).shadow(ring.clone())
                                    } else {
                                        this.text_color(colors.text_muted)
                                            .hover(|style| style.text_color(colors.text))
                                    }
                                })
                                .child(choice.label.clone())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.pick_option(option_id.clone(), choice_id.clone(), cx)
                                }))
                        })),
                )
                .into_any_element();
        }
        let option_id = option.id.clone();
        let next = next_choice(option, &current);
        menu_row(
            SharedString::from(format!("picker-option-{}", option.id)),
            cx,
        )
        .h(px(SETTING_ROW_HEIGHT))
        .py(px(0.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(option.label.clone()),
        )
        .child(
            div()
                .max_w(px(120.))
                .truncate()
                .text_size(ui(12.))
                .text_color(colors.text_muted)
                .child(selection.option_value(option)),
        )
        .child(glyph(IconName::AgentArrowRight, 10., colors.text_muted))
        .on_click(cx.listener(move |this, _, _, cx| {
            if let Some(next) = next.clone() {
                this.pick_option(option_id.clone(), next, cx);
            }
        }))
        .into_any_element()
    }

    fn render_permission_rows(
        &self,
        kind: AgentKind,
        current: PermissionMode,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = cx.theme().colors();
        let harness = kind.harness_id();
        AgentChatSettings::get_global(cx)
            .permission_choices(kind)
            .into_iter()
            .map(|mode| {
                let selected = mode == current;
                menu_row(
                    SharedString::from(format!("picker-permission-{mode:?}")),
                    cx,
                )
                .when(selected, |this| {
                    this.bg(selected_row(cx)).shadow(selected_ring(cx))
                })
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(ui(12.5))
                                .text_color(permission_color(mode, colors.text, cx))
                                .child(view::permission_label(mode, harness)),
                        )
                        .child(
                            div()
                                .text_size(ui(11.))
                                .text_color(colors.text_muted)
                                .child(view::permission_description(mode, harness)),
                        ),
                )
                .child(check_slot(selected, cx))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_permission(mode, cx)))
                .into_any_element()
            })
            .collect()
    }

    fn render_permission_link(
        &self,
        kind: AgentKind,
        current: PermissionMode,
        cx: &Context<Self>,
    ) -> AnyElement {
        let muted = cx.theme().colors().text_muted;
        menu_row("picker-setting-permissions", cx)
            .h(px(SETTING_ROW_HEIGHT))
            .py(px(0.))
            .child(div().flex_1().min_w_0().truncate().child(t!("Permissions")))
            .child(
                div()
                    .max_w(px(120.))
                    .truncate()
                    .text_size(ui(12.))
                    .text_color(permission_color(current, muted, cx))
                    .child(view::permission_label(current, kind.harness_id())),
            )
            .child(glyph(IconName::AgentArrowRight, 10., muted))
            .on_click(cx.listener(|this, _, _, cx| {
                this.showing_permissions = true;
                cx.notify();
            }))
            .into_any_element()
    }

    fn render_model_menu(
        &self,
        kind: AgentKind,
        models: &[Model],
        selection: &Selection,
        permission: PermissionMode,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let controls = AgentChatSettings::get_global(cx).composer_controls;
        let in_menu = |placement| placement == AgentChatControlPlacement::Menu;
        let mut lower: Vec<AnyElement> = Vec::new();
        if in_menu(controls.effort) {
            lower.extend(self.render_effort_row(selection, cx));
        }
        if in_menu(controls.ultracode)
            && let Some(toggle) = selection.ultracode()
        {
            lower.push(self.render_switch_row("picker-ultracode", "Ultracode".into(), toggle, cx));
        }
        if in_menu(controls.fast_mode)
            && let Some(toggle) = selection.fast()
        {
            lower.push(self.render_switch_row("picker-fast", t!("Fast mode"), toggle, cx));
        }
        if in_menu(controls.model_options) {
            lower.extend(
                selection
                    .other_options()
                    .iter()
                    .map(|option| self.render_option_row(selection, option, cx)),
            );
        }
        let has_lower = !lower.is_empty();
        let permissions_in_menu = in_menu(controls.permission_mode);
        v_flex()
            .w(px(if has_lower || permissions_in_menu {
                MODEL_MENU_WIDTH
            } else {
                MODELS_ONLY_WIDTH
            }))
            .child(self.render_model_list(kind, models, selection, cx))
            .when(has_lower, |this| this.child(divider(cx)).children(lower))
            .when(permissions_in_menu, |this| {
                this.child(divider(cx))
                    .child(self.render_permission_link(kind, permission, cx))
            })
    }

    fn render_permissions_page(
        &self,
        kind: AgentKind,
        permission: PermissionMode,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().colors().text_muted;
        v_flex()
            .w(px(PERMISSIONS_MENU_WIDTH))
            .child(
                menu_row("picker-permissions-back", cx)
                    .text_size(ui(12.))
                    .text_color(muted)
                    .tooltip(Tooltip::text(t!("Back")))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.showing_permissions = false;
                        cx.notify();
                    }))
                    .child(back_glyph(12., muted))
                    .child(t!("Permissions")),
            )
            .children(self.render_permission_rows(kind, permission, cx))
    }
}

fn setting_row(cx: &App) -> Div {
    h_flex()
        .h(px(SETTING_ROW_HEIGHT))
        .flex_none()
        .px(px(8.))
        .gap(px(8.))
        .text_size(ui(13.))
        .text_color(cx.theme().colors().text.opacity(0.9))
}

impl EventEmitter<DismissEvent> for ModelPicker {}

impl Focusable for ModelPicker {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ModelPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let kind = session.kind();
        let settings = session.settings().clone();
        let models = self
            .store
            .read(cx)
            .picker_models(kind, settings.model.as_deref());
        let selection = Selection::resolve(&models, &settings);
        let permission = settings.permission.for_harness(kind.harness_id());
        let card = popover_card(cx)
            .key_context("menu")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &menu::Cancel, _, cx| cx.emit(DismissEvent)))
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(DismissEvent)));
        match self.menu {
            PickerMenu::Model if self.showing_permissions => card
                .child(self.render_permissions_page(kind, permission, cx))
                .into_any_element(),
            PickerMenu::Model => card
                .child(self.render_model_menu(kind, &models, &selection, permission, cx))
                .into_any_element(),
            PickerMenu::Effort => {
                let colors = cx.theme().colors();
                card.p(px(3.))
                    .w(px(EFFORT_MENU_WIDTH))
                    .rounded(px(9.))
                    .children(selection.ladder().into_iter().map(|level| {
                        menu_row(SharedString::from(format!("picker-effort-{level:?}")), cx)
                            .px(px(6.))
                            .py(px(3.))
                            .gap(px(6.))
                            .rounded(px(SMALL_ITEM_RADIUS))
                            .text_size(ui(12.))
                            .child(
                                div()
                                    .flex_1()
                                    .text_color(colors.text)
                                    .child(view::reasoning_label(level)),
                            )
                            .child(check_slot(selection.reasoning == Some(level), cx))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.pick_effort(level, cx)),
                            )
                    }))
                    .into_any_element()
            }
            PickerMenu::Options => card
                .w(px(OPTIONS_MENU_WIDTH))
                .child(menu_head(t!("Model options"), cx))
                .children(
                    selection
                        .other_options()
                        .iter()
                        .map(|option| self.render_option_row(&selection, option, cx)),
                )
                .into_any_element(),
            PickerMenu::Permissions => card
                .w(px(PERMISSIONS_MENU_WIDTH))
                .child(menu_head(t!("Permissions"), cx))
                .children(self.render_permission_rows(kind, permission, cx))
                .into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_picker(
        menu: PickerMenu,
        cx: &mut gpui::TestAppContext,
    ) -> (
        Entity<ModelPicker>,
        Entity<AgentSession>,
        tempfile::TempDir,
        &mut gpui::VisualTestContext,
    ) {
        cx.update(|cx| {
            workspace::AppState::test(cx);
            editor::init(cx);
        });
        let directory = tempfile::tempdir().expect("temporary directory");
        let store = crate::session::tests::new_store(directory.path(), cx);
        let session = store.update(cx, |store, cx| {
            store.create_session(AgentKind::Claude, directory.path().to_path_buf(), cx)
        });
        let (picker, cx) = cx.add_window_view(|window, cx| {
            ModelPicker::new(session.clone(), store.clone(), menu, window, cx)
        });
        (picker, session, directory, cx)
    }

    #[gpui::test]
    async fn picking_a_permission_mode_saves_it_and_returns(cx: &mut gpui::TestAppContext) {
        let (picker, session, _directory, cx) = new_picker(PickerMenu::Model, cx);
        picker.update(cx, |picker, cx| {
            picker.showing_permissions = true;
            picker.pick_permission(PermissionMode::FullAccess, cx)
        });
        assert_eq!(
            session.read_with(cx, |session, _| session.settings().permission),
            PermissionMode::FullAccess
        );
        assert!(picker.read_with(cx, |picker, _| !picker.showing_permissions));
    }

    #[gpui::test]
    async fn picking_an_effort_saves_it(cx: &mut gpui::TestAppContext) {
        let (picker, session, _directory, cx) = new_picker(PickerMenu::Effort, cx);
        picker.update(cx, |picker, cx| picker.pick_effort(ReasoningLevel::Max, cx));
        assert_eq!(
            session.read_with(cx, |session, _| session.settings().reasoning),
            Some(ReasoningLevel::Max)
        );
    }

    #[test]
    fn ultracode_and_fast_mode_are_switches_apart_from_the_other_options() {
        let opus = agent_harness::claude::catalog::static_models()
            .into_iter()
            .find(|model| model.id == "claude-opus-5-5")
            .expect("Opus 5.5 is a static model");
        let mut settings = RunSettings {
            model: Some(opus.id.clone()),
            ..RunSettings::default()
        };
        let selection = Selection::resolve(std::slice::from_ref(&opus), &settings);
        let ultracode = selection.ultracode().expect("Opus 5.5 offers Ultracode");
        assert!(!ultracode.is_on);
        assert_eq!(ultracode.flipped(), "on");
        assert!(selection.fast().is_some());
        let others: Vec<String> = selection
            .other_options()
            .into_iter()
            .map(|option| option.id)
            .collect();
        assert_eq!(others, ["contextWindow"]);
        settings.options.insert(
            view::ULTRACODE_OPTION.into(),
            serde_json::Value::String("on".into()),
        );
        let selection = Selection::resolve(std::slice::from_ref(&opus), &settings);
        assert!(selection.ultracode().is_some_and(|toggle| toggle.is_on));
    }
}
