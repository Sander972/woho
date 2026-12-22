use crate::{Model, ModelOption, ModelOptionChoice, ReasoningLevel};

fn contains_any(hay: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| hay.contains(n))
}

pub(crate) fn supports_xhigh(model: &str) -> bool {
    contains_any(
        model,
        &[
            "fable-5", "opus-4-7", "opus-4-8", "opus-4-9", "opus-5", "opus-6", "opus-7", "opus-8",
            "opus-9", "sonnet-5", "sonnet-6", "sonnet-7", "sonnet-8", "sonnet-9",
        ],
    )
}

pub(crate) fn to_effort(
    reasoning: Option<ReasoningLevel>,
    model: Option<&str>,
) -> Option<&'static str> {
    let base = match reasoning? {
        ReasoningLevel::Minimal | ReasoningLevel::Low => "low",
        ReasoningLevel::Medium => "medium",
        ReasoningLevel::High => "high",
        ReasoningLevel::XHigh => "xhigh",
        ReasoningLevel::Max | ReasoningLevel::Ultra => "max",
    };
    if base == "xhigh" && !model.is_some_and(supports_xhigh) {
        return Some("max");
    }
    Some(base)
}

fn toggle(id: &str, label: &str) -> ModelOption {
    ModelOption {
        id: id.into(),
        label: label.into(),
        choices: vec![
            ModelOptionChoice {
                id: "off".into(),
                label: i18n::t!("Off").to_string(),
            },
            ModelOptionChoice {
                id: "on".into(),
                label: i18n::t!("On").to_string(),
            },
        ],
        default_choice: "off".into(),
    }
}

pub(crate) const THINKING_OPTION: &str = "thinking";
pub(crate) use crate::view::ULTRACODE_OPTION;

fn ultracode_toggle() -> ModelOption {
    toggle(ULTRACODE_OPTION, "Ultracode")
}

fn thinking_toggle() -> ModelOption {
    ModelOption {
        default_choice: if user_thinks_by_default() {
            "on"
        } else {
            "off"
        }
        .into(),
        ..toggle(THINKING_OPTION, &i18n::tc!("model option", "Thinking"))
    }
}

/// Claude Code thinks unless the user's `alwaysThinkingEnabled` is false, so the untouched picker shows what the CLI will do.
// shortcut: reads only the user settings file, not project or managed settings; upgrade if the picker must reflect those too.
fn user_thinks_by_default() -> bool {
    thinks_by_default(&super::claude_config_dir().join("settings.json"))
}

fn thinks_by_default(path: &std::path::Path) -> bool {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|settings| settings.get("alwaysThinkingEnabled")?.as_bool())
        != Some(false)
}

#[cfg(test)]
#[test]
fn thinking_default_follows_always_thinking_enabled() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert!(thinks_by_default(&path));
    std::fs::write(&path, r#"{"alwaysThinkingEnabled":false}"#).unwrap();
    assert!(!thinks_by_default(&path));
    std::fs::write(&path, r#"{"alwaysThinkingEnabled":true}"#).unwrap();
    assert!(thinks_by_default(&path));
    std::fs::write(&path, "invalid").unwrap();
    assert!(thinks_by_default(&path));
}

pub(crate) fn context_window() -> ModelOption {
    ModelOption {
        id: CONTEXT_WINDOW_OPTION.into(),
        label: i18n::t!("Context Window").to_string(),
        choices: vec![
            ModelOptionChoice {
                id: "200k".into(),
                label: "200K".into(),
            },
            ModelOptionChoice {
                id: "1m".into(),
                label: "1M".into(),
            },
        ],
        default_choice: "1m".into(),
    }
}

const FULL_LADDER: &[ReasoningLevel] = &[
    ReasoningLevel::Low,
    ReasoningLevel::Medium,
    ReasoningLevel::High,
    ReasoningLevel::XHigh,
    ReasoningLevel::Max,
];

fn model(
    id: &str,
    label: &str,
    description: &str,
    ladder: &[ReasoningLevel],
    options: Vec<ModelOption>,
) -> Model {
    Model {
        id: id.into(),
        label: label.into(),
        description: (!description.is_empty()).then(|| description.into()),
        reasoning_levels: ladder.to_vec(),
        options,
    }
}

pub(crate) fn configured_models() -> Vec<Model> {
    let root = std::env::var_os("CLAUDE_CONFIG_DIR")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| crate::executable::home_or_current_dir().join(".claude"));
    models_with_settings(&root.join("settings.json"))
}

fn models_with_settings(path: &std::path::Path) -> Vec<Model> {
    let mut models = static_models();
    let settings = std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .unwrap_or_default();
    let ids = std::iter::once(settings.get("model")).chain(
        [
            "ANTHROPIC_MODEL",
            "ANTHROPIC_SMALL_FAST_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
        ]
        .into_iter()
        .map(|key| settings.get("env").and_then(|env| env.get(key))),
    );
    for id in ids
        .flatten()
        .filter_map(|v| v.as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
    {
        if !models.iter().any(|m| m.id == id) {
            models.push(Model {
                id: id.into(),
                label: id.into(),
                description: None,
                reasoning_levels: FULL_LADDER.to_vec(),
                options: vec![ultracode_toggle()],
            });
        }
    }
    models
}

#[cfg(test)]
#[test]
fn settings_models_keep_manifest_and_full_ladder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(
        &path,
        serde_json::json!({"model":"gateway/model", "env": {
            "ANTHROPIC_MODEL":"gateway/model", "ANTHROPIC_SMALL_FAST_MODEL":"fast",
            "ANTHROPIC_DEFAULT_OPUS_MODEL":"opus", "ANTHROPIC_DEFAULT_SONNET_MODEL":"sonnet",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL":"haiku"
        }})
        .to_string(),
    )
    .unwrap();
    let models = models_with_settings(&path);
    assert_eq!(&models[..static_models().len()], static_models());
    assert_eq!(models.len(), static_models().len() + 5);
    for model in &models[static_models().len()..] {
        assert_eq!(model.label, model.id);
        assert_eq!(model.reasoning_levels, FULL_LADDER);
    }
    std::fs::write(&path, "invalid").unwrap();
    assert_eq!(models_with_settings(&path), static_models());
}

pub(super) fn with_discovered_models(
    mut models: Vec<Model>,
    response: &serde_json::Value,
) -> Result<Vec<Model>, crate::HarnessError> {
    let entries = response
        .get("response")
        .and_then(|v| v.get("models"))
        .and_then(serde_json::Value::as_array)
        .filter(|entries| !entries.is_empty())
        .ok_or_else(|| {
            crate::HarnessError::Protocol("Claude returned an empty model catalog".into())
        })?;
    let mut ordered: Vec<Model> = Vec::new();
    let mut default = None;
    let mut unnamed_default: Option<String> = None;
    let mut valid = false;
    let mut sizes: Vec<(String, Vec<String>)> = Vec::new();
    let mut thinking_support: Vec<(String, bool)> = Vec::new();
    for entry in entries {
        let text = |key: &str| {
            entry
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
        };
        let Some(full_id) = text("resolvedModel").or_else(|| text("value")) else {
            continue;
        };
        let (id, size) = split_context_size(full_id);
        let size = size.or_else(|| text("value").and_then(|value| split_context_size(value).1));
        // Bare aliases cannot be persisted as selections.
        if is_bare_alias(id) {
            continue;
        }
        valid = true;
        if let Some(supported) = entry
            .get("supportsThinkingOff")
            .and_then(serde_json::Value::as_bool)
        {
            thinking_support.push((id.to_owned(), supported));
        }
        if text("value") == Some("default") {
            default = Some(id.to_owned());
        }
        if let Some(size) = size {
            match sizes.iter_mut().find(|(base, _)| base == id) {
                Some((_, found)) if !found.contains(&size) => found.push(size),
                Some(_) => {}
                None => sizes.push((id.to_owned(), vec![size])),
            }
        }
        if let Some(listed) = ordered.iter_mut().find(|model| model.id == id) {
            // Claude lists its default first as "Default (recommended)"; the alias row after it carries the model's own name.
            if unnamed_default
                .take_if(|unnamed| unnamed.as_str() == id)
                .is_some()
            {
                listed.label = text("displayName").unwrap_or(id).into();
                listed.description = text("description").map(str::to_owned);
            }
            continue;
        }
        if let Some(index) = models.iter().position(|model| model.id == id) {
            ordered.push(models.remove(index));
            continue;
        }
        let mut ladder = Vec::new();
        for effort in entry
            .get("supportedEffortLevels")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
        {
            let level = match effort {
                "low" => ReasoningLevel::Low,
                "medium" => ReasoningLevel::Medium,
                "high" => ReasoningLevel::High,
                "xhigh" => ReasoningLevel::XHigh,
                "max" => ReasoningLevel::Max,
                _ => continue,
            };
            if !ladder.contains(&level) {
                ladder.push(level);
            }
        }
        let options = if ladder.contains(&ReasoningLevel::XHigh) {
            vec![ultracode_toggle()]
        } else {
            vec![]
        };
        // The default row's own name is "Default (recommended)", so it shows the id until its alias row names it.
        let named = |key: &str| text(key).filter(|_| text("value") != Some("default"));
        if text("value") == Some("default") {
            unnamed_default = Some(id.to_owned());
        }
        ordered.push(Model {
            id: id.into(),
            label: named("displayName").unwrap_or(id).into(),
            description: named("description").map(str::to_owned),
            reasoning_levels: ladder,
            options,
        });
    }
    if !valid {
        return Err(crate::HarnessError::Protocol(
            "Claude returned an empty model catalog".into(),
        ));
    }
    // An alias from the user's settings (`"model": "opus"`) is already listed under its real name.
    ordered.extend(
        models
            .into_iter()
            .filter(|model| !is_bare_alias(split_context_size(&model.id).0)),
    );
    let mut models = ordered;
    for (base, found) in sizes {
        if let Some(model) = models.iter_mut().find(|model| model.id == base) {
            model
                .options
                .retain(|option| option.id != CONTEXT_WINDOW_OPTION);
            model.options.insert(0, discovered_context_window(found));
        }
    }
    for (base, supported) in thinking_support {
        let Some(model) = models.iter_mut().find(|model| model.id == base) else {
            continue;
        };
        let offered = model
            .options
            .iter()
            .any(|option| option.id == THINKING_OPTION);
        if supported && !offered {
            model.options.push(thinking_toggle());
        } else if !supported {
            model.options.retain(|option| option.id != THINKING_OPTION);
        }
    }
    if let Some(default) = default
        && let Some(index) = models.iter().position(|m| m.id == default)
    {
        let model = models.remove(index);
        models.insert(0, model);
    }
    Ok(models)
}

fn is_bare_alias(id: &str) -> bool {
    matches!(id, "default" | "opus" | "sonnet" | "haiku" | "fable")
}

pub(crate) const CONTEXT_WINDOW_OPTION: &str = "contextWindow";
const STANDARD_CONTEXT: (&str, &str) = ("200k", "200K");

pub(crate) fn split_context_size(id: &str) -> (&str, Option<String>) {
    let parsed = id
        .strip_suffix(']')
        .and_then(|rest| rest.rsplit_once('['))
        .filter(|(base, size)| !base.is_empty() && context_tokens(size).is_some());
    match parsed {
        Some((base, size)) => (base, Some(size.to_ascii_lowercase())),
        None => (id, None),
    }
}

fn context_tokens(size: &str) -> Option<u64> {
    let size = size.to_ascii_lowercase();
    let (digits, scale) = match size.strip_suffix('m') {
        Some(digits) => (digits, 1_000_000),
        None => (size.strip_suffix('k')?, 1_000),
    };
    digits
        .parse::<u64>()
        .ok()
        .filter(|count| *count > 0)
        .map(|count| count * scale)
}

fn discovered_context_window(mut sizes: Vec<String>) -> ModelOption {
    sizes.sort_by_key(|size| context_tokens(size));
    let largest = sizes.last().cloned();
    let mut choices = vec![ModelOptionChoice {
        id: STANDARD_CONTEXT.0.into(),
        label: STANDARD_CONTEXT.1.into(),
    }];
    choices.extend(
        sizes
            .into_iter()
            .filter(|size| size != STANDARD_CONTEXT.0)
            .map(|size| ModelOptionChoice {
                label: size.to_ascii_uppercase(),
                id: size,
            }),
    );
    ModelOption {
        id: CONTEXT_WINDOW_OPTION.into(),
        label: i18n::t!("Context Window").to_string(),
        choices,
        default_choice: largest.unwrap_or_else(|| STANDARD_CONTEXT.0.into()),
    }
}

pub(crate) fn model_argument(
    model: &str,
    choice: Option<&str>,
    discovered: Option<&[Model]>,
) -> String {
    let (base, saved_size) = split_context_size(model);
    let known = discovered
        .and_then(|models| models.iter().find(|candidate| candidate.id == base))
        .cloned()
        .or_else(|| {
            configured_models()
                .into_iter()
                .find(|candidate| candidate.id == base)
        });
    let option = known.as_ref().and_then(|candidate| {
        candidate
            .options
            .iter()
            .find(|option| option.id == CONTEXT_WINDOW_OPTION)
            .cloned()
    });
    let offered = |size: &str| {
        option
            .as_ref()
            .is_some_and(|option| option.choices.iter().any(|offered| offered.id == size))
    };
    let size = match &option {
        Some(option) => choice
            .filter(|choice| offered(choice))
            .or(saved_size.as_deref().filter(|size| offered(size)))
            .unwrap_or(&option.default_choice)
            .to_owned(),
        // A model Woho knows to have a single size must not get a stale size from another model.
        None if known.is_some() => return base.to_owned(),
        None => match choice.map(str::to_ascii_lowercase).or(saved_size) {
            Some(size) => size,
            None => return base.to_owned(),
        },
    };
    if size == STANDARD_CONTEXT.0 || context_tokens(&size).is_none() {
        base.to_owned()
    } else {
        format!("{base}[{size}]")
    }
}

pub fn static_models() -> Vec<Model> {
    vec![
        model(
            "claude-fable-5-1",
            "Fable 5.1",
            "Most intelligent model for building agents",
            FULL_LADDER,
            vec![context_window(), ultracode_toggle()],
        ),
        model(
            "claude-fable-5",
            "Fable 5",
            "Previous generation Fable",
            FULL_LADDER,
            vec![context_window(), ultracode_toggle()],
        ),
        model(
            "claude-opus-5-5",
            "Opus 5.5",
            "Best for everyday, complex tasks",
            FULL_LADDER,
            vec![
                context_window(),
                toggle("fastMode", &i18n::t!("Fast Mode")),
                ultracode_toggle(),
            ],
        ),
        model(
            "claude-opus-4-8",
            "Opus 4.8",
            "Previous generation Opus",
            FULL_LADDER,
            vec![
                toggle("fastMode", &i18n::t!("Fast Mode")),
                ultracode_toggle(),
            ],
        ),
        model(
            "claude-opus-4-7",
            "Opus 4.7",
            "Older generation Opus",
            FULL_LADDER,
            vec![toggle("fastMode", &i18n::t!("Fast Mode"))],
        ),
        model(
            "claude-sonnet-5",
            "Sonnet 5",
            "Balanced speed and intelligence",
            FULL_LADDER,
            vec![context_window()],
        ),
        model(
            "claude-haiku-4-5",
            "Haiku 4.5",
            "Fastest model for everyday tasks",
            &[],
            vec![thinking_toggle()],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effort_maps_special_modes() {
        assert_eq!(to_effort(None, None), None);
        assert_eq!(
            to_effort(Some(ReasoningLevel::Minimal), Some("claude-fable-5")),
            Some("low")
        );
        assert_eq!(
            to_effort(Some(ReasoningLevel::Ultra), Some("claude-fable-5")),
            Some("max")
        );
        assert_eq!(
            to_effort(Some(ReasoningLevel::XHigh), Some("claude-opus-4-5")),
            Some("max")
        );
        assert_eq!(to_effort(Some(ReasoningLevel::XHigh), None), Some("max"));
    }

    #[test]
    fn context_sizes_come_from_model_suffixes() {
        assert_eq!(
            split_context_size("claude-opus-5-5[1m]"),
            ("claude-opus-5-5", Some("1m".into()))
        );
        assert_eq!(
            split_context_size("claude-x[2M]"),
            ("claude-x", Some("2m".into()))
        );
        assert_eq!(
            split_context_size("claude-x[500k]"),
            ("claude-x", Some("500k".into()))
        );
        assert_eq!(
            split_context_size("gateway/model[beta]"),
            ("gateway/model[beta]", None)
        );
        assert_eq!(split_context_size("[1m]"), ("[1m]", None));

        let option = discovered_context_window(vec!["2m".into(), "1m".into()]);
        let ids: Vec<&str> = option
            .choices
            .iter()
            .map(|choice| choice.id.as_str())
            .collect();
        assert_eq!(ids, ["200k", "1m", "2m"]);
        assert_eq!(option.default_choice, "2m");
        assert_eq!(option.choices[2].label, "2M");

        let models = static_models();
        let selected = crate::view::selected_catalog_model(&models, Some("claude-opus-5-5[1m]"));
        assert_eq!(
            selected.map(|model| model.id.as_str()),
            Some("claude-opus-5-5")
        );
    }

    #[test]
    fn default_row_takes_the_name_of_its_alias_row() {
        let response = serde_json::json!({"response":{"models":[
            {"value":"default", "resolvedModel":"claude-new-9", "displayName":"Default (recommended)", "description":"New 9 · Smart"},
            {"value":"opus", "resolvedModel":"claude-new-9", "displayName":"New 9", "description":"Smart"},
            {"value":"claude-new-9", "displayName":"Pinned New 9"},
            {"value":"sonnet", "resolvedModel":"claude-other-9", "displayName":"Other 9"},
        ]}});
        let alias = |id: &str| model(id, id, "", &[], vec![]);
        let configured = vec![alias("opus"), alias("sonnet[1m]"), alias("gateway/model")];
        let models = with_discovered_models(configured, &response).unwrap();
        let labels: Vec<&str> = models.iter().map(|model| model.label.as_str()).collect();
        assert_eq!(labels, ["New 9", "Other 9", "gateway/model"]);
        assert_eq!(models[0].description.as_deref(), Some("Smart"));

        let alone = serde_json::json!({"response":{"models":[
            {"value":"default", "resolvedModel":"claude-new-9", "displayName":"Default (recommended)", "description":"New 9 · Smart"},
        ]}});
        let models = with_discovered_models(Vec::new(), &alone).unwrap();
        assert_eq!(models[0].label, "claude-new-9");
        assert_eq!(models[0].description, None);
    }

    #[test]
    fn model_argument_uses_the_choice_or_the_largest_size() {
        let discovered = vec![Model {
            id: "claude-new".into(),
            label: "New".into(),
            description: None,
            reasoning_levels: Vec::new(),
            options: vec![discovered_context_window(vec!["1m".into(), "2m".into()])],
        }];
        let argument =
            |model: &str, choice: Option<&str>| model_argument(model, choice, Some(&discovered));
        assert_eq!(argument("claude-new", None), "claude-new[2m]");
        assert_eq!(argument("claude-new", Some("1m")), "claude-new[1m]");
        assert_eq!(argument("claude-new", Some("200k")), "claude-new");
        assert_eq!(argument("claude-new", Some("9m")), "claude-new[2m]");
        assert_eq!(argument("claude-new[1m]", None), "claude-new[1m]");
        assert_eq!(argument("claude-new[1m]", Some("200k")), "claude-new");
        assert_eq!(argument("claude-opus-5-5", None), "claude-opus-5-5[1m]");
        assert_eq!(argument("claude-haiku-4-5", Some("1m")), "claude-haiku-4-5");
        assert_eq!(argument("claude-haiku-4-5[1m]", None), "claude-haiku-4-5");
        assert_eq!(argument("gateway/model", Some("1m")), "gateway/model[1m]");
        assert_eq!(argument("gateway/model", None), "gateway/model");
    }

    #[test]
    fn xhigh_family_matching() {
        assert!(supports_xhigh("claude-fable-5"));
        assert!(supports_xhigh("claude-fable-5-1"));
        assert!(supports_xhigh("claude-opus-5"));
        assert!(supports_xhigh("claude-opus-5-5"));
        assert!(supports_xhigh("claude-opus-5-5[1m]"));
        assert!(supports_xhigh("claude-opus-4-7-20260101"));
        assert!(!supports_xhigh("claude-opus-4-5"));
        assert!(!supports_xhigh("claude-sonnet-4-5"));
    }
}
