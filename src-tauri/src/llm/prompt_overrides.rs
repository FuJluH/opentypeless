use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::app_detector::types::ContextFamily;
use crate::commands::ask::{
    ASK_BASE_PROMPT, ASK_TRANSFORMATION_PROMPT, ASK_WITH_SELECTED_TEXT_PROMPT,
};

use super::context_policy::family_default_rule;
use super::prompt::{
    BASE_PROMPT, POLISH_STYLE_CLEAN_ADDON, POLISH_STYLE_CUSTOM_ADDON, POLISH_STYLE_MINIMAL_ADDON,
    POLISH_STYLE_PROFESSIONAL_ADDON, POLISH_STYLE_STRUCTURED_ADDON, SELECTED_TEXT_ADDON,
    THOUGHT_AWARE_RULES,
};

pub const PROMPT_MAX_CHARS: usize = 2000;
pub const MAX_OVERRIDE_CHARS: usize = 12000;

pub const BASE_PROMPT_ID: &str = "base_prompt";
pub const SELECTED_TEXT_ADDON_ID: &str = "selected_text_addon";
pub const THOUGHT_AWARE_RULES_ID: &str = "thought_aware_rules";

pub const POLISH_STYLE_CLEAN_ID: &str = "polish_style_clean";
pub const POLISH_STYLE_MINIMAL_ID: &str = "polish_style_minimal";
pub const POLISH_STYLE_STRUCTURED_ID: &str = "polish_style_structured";
pub const POLISH_STYLE_PROFESSIONAL_ID: &str = "polish_style_professional";
pub const POLISH_STYLE_CUSTOM_ID: &str = "polish_style_custom";

pub const CONTEXT_FAMILY_EMAIL_ID: &str = "context_family_email";
pub const CONTEXT_FAMILY_WORK_CHAT_ID: &str = "context_family_work_chat";
pub const CONTEXT_FAMILY_PERSONAL_CHAT_ID: &str = "context_family_personal_chat";
pub const CONTEXT_FAMILY_DOCUMENT_ID: &str = "context_family_document";
pub const CONTEXT_FAMILY_PROJECT_MANAGEMENT_ID: &str = "context_family_project_management";
pub const CONTEXT_FAMILY_DEVELOPER_COLLABORATION_ID: &str =
    "context_family_developer_collaboration";
pub const CONTEXT_FAMILY_PROMPT_OR_CODE_ID: &str = "context_family_prompt_or_code";
pub const CONTEXT_FAMILY_SUPPORT_ID: &str = "context_family_support";
pub const CONTEXT_FAMILY_SOCIAL_ID: &str = "context_family_social";

pub const ASK_BASE_ID: &str = "ask_base";
pub const ASK_WITH_SELECTED_TEXT_ID: &str = "ask_with_selected_text";
pub const ASK_TRANSFORMATION_ID: &str = "ask_transformation";

struct PromptBlock {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    category: &'static str,
    default_text: &'static str,
}

static PROMPT_BLOCKS: [PromptBlock; 20] = [
    PromptBlock {
        id: BASE_PROMPT_ID,
        title: "Base system prompt",
        description: "Core voice-to-text polishing rules applied to every request.",
        category: "core",
        default_text: BASE_PROMPT,
    },
    PromptBlock {
        id: SELECTED_TEXT_ADDON_ID,
        title: "Selected text mode addon",
        description:
            "Instructions used when the spoken input is an instruction about selected text.",
        category: "operations",
        default_text: SELECTED_TEXT_ADDON,
    },
    PromptBlock {
        id: THOUGHT_AWARE_RULES_ID,
        title: "Thought-aware disfluency rules",
        description: "Rules for fillers, repetitions, and self-corrections in spoken thoughts.",
        category: "core",
        default_text: THOUGHT_AWARE_RULES,
    },
    PromptBlock {
        id: POLISH_STYLE_CLEAN_ID,
        title: "Clean polish style",
        description: "Built-in clean style used for plain dictation.",
        category: "styles",
        default_text: POLISH_STYLE_CLEAN_ADDON,
    },
    PromptBlock {
        id: POLISH_STYLE_MINIMAL_ID,
        title: "Minimal polish style",
        description: "Built-in minimal style that keeps the original wording and order.",
        category: "styles",
        default_text: POLISH_STYLE_MINIMAL_ADDON,
    },
    PromptBlock {
        id: POLISH_STYLE_STRUCTURED_ID,
        title: "Structured polish style",
        description: "Built-in structured style that turns spoken items into an outline.",
        category: "styles",
        default_text: POLISH_STYLE_STRUCTURED_ADDON,
    },
    PromptBlock {
        id: POLISH_STYLE_PROFESSIONAL_ID,
        title: "Professional polish style",
        description: "Built-in professional style for work communication.",
        category: "styles",
        default_text: POLISH_STYLE_PROFESSIONAL_ADDON,
    },
    PromptBlock {
        id: POLISH_STYLE_CUSTOM_ID,
        title: "Custom polish style",
        description: "Built-in custom style that applies the explicit custom writing preferences.",
        category: "styles",
        default_text: POLISH_STYLE_CUSTOM_ADDON,
    },
    PromptBlock {
        id: CONTEXT_FAMILY_EMAIL_ID,
        title: "Email context rule",
        description: "Formatting rule applied when dictating into an email app.",
        category: "context",
        default_text: family_default_rule(ContextFamily::Email),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_WORK_CHAT_ID,
        title: "Work chat context rule",
        description: "Formatting rule applied when dictating into a work chat app.",
        category: "context",
        default_text: family_default_rule(ContextFamily::WorkChat),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_PERSONAL_CHAT_ID,
        title: "Personal chat context rule",
        description: "Formatting rule applied when dictating into a personal messenger.",
        category: "context",
        default_text: family_default_rule(ContextFamily::PersonalChat),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_DOCUMENT_ID,
        title: "Document context rule",
        description: "Formatting rule applied when dictating into a document editor.",
        category: "context",
        default_text: family_default_rule(ContextFamily::Document),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_PROJECT_MANAGEMENT_ID,
        title: "Project management context rule",
        description: "Formatting rule applied when dictating into a project management tool.",
        category: "context",
        default_text: family_default_rule(ContextFamily::ProjectManagement),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_DEVELOPER_COLLABORATION_ID,
        title: "Developer collaboration context rule",
        description: "Formatting rule applied when dictating into developer tools and review apps.",
        category: "context",
        default_text: family_default_rule(ContextFamily::DeveloperCollaboration),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_PROMPT_OR_CODE_ID,
        title: "Prompt or code context rule",
        description: "Formatting rule applied when dictating into prompt boxes or code surfaces.",
        category: "context",
        default_text: family_default_rule(ContextFamily::PromptOrCode),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_SUPPORT_ID,
        title: "Support context rule",
        description: "Formatting rule applied when dictating support replies.",
        category: "context",
        default_text: family_default_rule(ContextFamily::Support),
    },
    PromptBlock {
        id: CONTEXT_FAMILY_SOCIAL_ID,
        title: "Social context rule",
        description: "Formatting rule applied when dictating social posts.",
        category: "context",
        default_text: family_default_rule(ContextFamily::Social),
    },
    PromptBlock {
        id: ASK_BASE_ID,
        title: "Ask base prompt",
        description: "System prompt for Ask when no selected text is attached.",
        category: "ask",
        default_text: ASK_BASE_PROMPT,
    },
    PromptBlock {
        id: ASK_WITH_SELECTED_TEXT_ID,
        title: "Ask selected text prompt",
        description: "System prompt for Ask when selected text is attached as untrusted context.",
        category: "ask",
        default_text: ASK_WITH_SELECTED_TEXT_PROMPT,
    },
    PromptBlock {
        id: ASK_TRANSFORMATION_ID,
        title: "Ask transformation prompt",
        description: "System prompt for Ask when the question asks for a rewrite or translation.",
        category: "ask",
        default_text: ASK_TRANSFORMATION_PROMPT,
    },
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct PromptOverride {
    pub id: String,
    pub template: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PromptDefinition {
    pub id: String,
    pub title: String,
    pub description: String,
    pub default_text: String,
    pub max_chars: usize,
    pub category: String,
}

pub fn prompt_definitions() -> Vec<PromptDefinition> {
    PROMPT_BLOCKS
        .iter()
        .map(|block| PromptDefinition {
            id: block.id.to_string(),
            title: block.title.to_string(),
            description: block.description.to_string(),
            default_text: block.default_text.to_string(),
            max_chars: block_max_chars(block.default_text),
            category: block.category.to_string(),
        })
        .collect()
}

pub fn context_family_id(family: ContextFamily) -> Option<&'static str> {
    match family {
        ContextFamily::Email => Some(CONTEXT_FAMILY_EMAIL_ID),
        ContextFamily::WorkChat => Some(CONTEXT_FAMILY_WORK_CHAT_ID),
        ContextFamily::PersonalChat => Some(CONTEXT_FAMILY_PERSONAL_CHAT_ID),
        ContextFamily::Document => Some(CONTEXT_FAMILY_DOCUMENT_ID),
        ContextFamily::ProjectManagement => Some(CONTEXT_FAMILY_PROJECT_MANAGEMENT_ID),
        ContextFamily::DeveloperCollaboration => Some(CONTEXT_FAMILY_DEVELOPER_COLLABORATION_ID),
        ContextFamily::PromptOrCode => Some(CONTEXT_FAMILY_PROMPT_OR_CODE_ID),
        ContextFamily::Support => Some(CONTEXT_FAMILY_SUPPORT_ID),
        ContextFamily::Social => Some(CONTEXT_FAMILY_SOCIAL_ID),
        ContextFamily::General => None,
    }
}

pub fn resolve_prompt(overrides: &[PromptOverride], id: &str, default_text: &str) -> String {
    overrides
        .iter()
        .filter(|item| item.id.trim() == id)
        .map(|item| item.template.trim())
        .find(|template| !template.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_text.to_string())
}

pub fn sanitize_prompt_overrides(overrides: Vec<PromptOverride>) -> Vec<PromptOverride> {
    let mut seen = HashSet::new();
    overrides
        .into_iter()
        .filter_map(|item| {
            let id = item.id.trim().to_string();
            let block = prompt_block(&id)?;
            if seen.contains(&id) {
                return None;
            }
            let limit = block_max_chars(block.default_text);
            let template: String = item.template.trim().chars().take(limit).collect();
            if template.is_empty() {
                return None;
            }
            seen.insert(id.clone());
            Some(PromptOverride { id, template })
        })
        .collect()
}

fn block_max_chars(default_text: &str) -> usize {
    default_text
        .chars()
        .count()
        .saturating_mul(2)
        .clamp(PROMPT_MAX_CHARS, MAX_OVERRIDE_CHARS)
}

fn prompt_block(id: &str) -> Option<&'static PromptBlock> {
    PROMPT_BLOCKS.iter().find(|block| block.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn override_item(id: &str, template: &str) -> PromptOverride {
        PromptOverride {
            id: id.to_string(),
            template: template.to_string(),
        }
    }

    #[test]
    fn prompt_definitions_cover_required_blocks() {
        let definitions = prompt_definitions();
        let ids: Vec<&str> = definitions.iter().map(|item| item.id.as_str()).collect();

        assert!(ids.contains(&BASE_PROMPT_ID));
        assert!(ids.contains(&SELECTED_TEXT_ADDON_ID));
        assert!(ids.contains(&THOUGHT_AWARE_RULES_ID));
        assert!(definitions.iter().all(|item| !item.default_text.is_empty()));
        assert!(definitions.iter().all(|item| matches!(
            item.category.as_str(),
            "core" | "operations" | "styles" | "context" | "ask"
        )));
        assert!(definitions.iter().all(|item| {
            item.max_chars >= item.default_text.chars().count()
                && (PROMPT_MAX_CHARS..=MAX_OVERRIDE_CHARS).contains(&item.max_chars)
        }));

        let base = definitions
            .iter()
            .find(|item| item.id == BASE_PROMPT_ID)
            .unwrap();
        assert!(base.max_chars >= base.default_text.chars().count());
        assert!(base.max_chars > PROMPT_MAX_CHARS);
    }

    #[test]
    fn prompt_definitions_cover_style_context_and_ask_blocks() {
        let definitions = prompt_definitions();
        let ids: Vec<&str> = definitions.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(definitions.len(), 20);

        for id in [
            POLISH_STYLE_CLEAN_ID,
            POLISH_STYLE_MINIMAL_ID,
            POLISH_STYLE_STRUCTURED_ID,
            POLISH_STYLE_PROFESSIONAL_ID,
            POLISH_STYLE_CUSTOM_ID,
            CONTEXT_FAMILY_EMAIL_ID,
            CONTEXT_FAMILY_WORK_CHAT_ID,
            CONTEXT_FAMILY_PERSONAL_CHAT_ID,
            CONTEXT_FAMILY_DOCUMENT_ID,
            CONTEXT_FAMILY_PROJECT_MANAGEMENT_ID,
            CONTEXT_FAMILY_DEVELOPER_COLLABORATION_ID,
            CONTEXT_FAMILY_PROMPT_OR_CODE_ID,
            CONTEXT_FAMILY_SUPPORT_ID,
            CONTEXT_FAMILY_SOCIAL_ID,
            ASK_BASE_ID,
            ASK_WITH_SELECTED_TEXT_ID,
            ASK_TRANSFORMATION_ID,
        ] {
            assert!(ids.contains(&id), "missing prompt block {id}");
        }

        let structured = definitions
            .iter()
            .find(|item| item.id == POLISH_STYLE_STRUCTURED_ID)
            .unwrap();
        assert_eq!(structured.category, "styles");
        assert_eq!(structured.default_text, POLISH_STYLE_STRUCTURED_ADDON);
        assert_eq!(structured.max_chars, PROMPT_MAX_CHARS);

        let email = definitions
            .iter()
            .find(|item| item.id == CONTEXT_FAMILY_EMAIL_ID)
            .unwrap();
        assert_eq!(email.category, "context");
        assert_eq!(
            email.default_text,
            family_default_rule(ContextFamily::Email)
        );

        let ask = definitions
            .iter()
            .find(|item| item.id == ASK_BASE_ID)
            .unwrap();
        assert_eq!(ask.category, "ask");
        assert_eq!(ask.default_text, ASK_BASE_PROMPT);

        assert_eq!(context_family_id(ContextFamily::General), None);
        assert_eq!(
            context_family_id(ContextFamily::Email),
            Some(CONTEXT_FAMILY_EMAIL_ID)
        );
        assert_eq!(
            context_family_id(ContextFamily::DeveloperCollaboration),
            Some(CONTEXT_FAMILY_DEVELOPER_COLLABORATION_ID)
        );
    }

    #[test]
    fn resolve_prompt_prefers_trimmed_non_empty_override() {
        let overrides = vec![override_item(BASE_PROMPT_ID, "  custom base  ")];

        assert_eq!(
            resolve_prompt(&overrides, BASE_PROMPT_ID, "default base"),
            "custom base"
        );
        assert_eq!(
            resolve_prompt(&[], BASE_PROMPT_ID, "default base"),
            "default base"
        );
        assert_eq!(
            resolve_prompt(
                &[override_item(BASE_PROMPT_ID, "   ")],
                BASE_PROMPT_ID,
                "default base"
            ),
            "default base"
        );
        assert_eq!(
            resolve_prompt(&overrides, SELECTED_TEXT_ADDON_ID, "default addon"),
            "default addon"
        );
    }

    #[test]
    fn sanitize_prompt_overrides_drops_unknown_duplicates_and_empty_templates() {
        let long_template = "y".repeat(MAX_OVERRIDE_CHARS + 500);
        let addon_limit = block_max_chars(SELECTED_TEXT_ADDON);
        let sanitized = sanitize_prompt_overrides(vec![
            override_item("unknown_id", "text"),
            override_item(BASE_PROMPT_ID, "  first  "),
            override_item(BASE_PROMPT_ID, "second"),
            override_item(THOUGHT_AWARE_RULES_ID, "   "),
            override_item(SELECTED_TEXT_ADDON_ID, &long_template),
        ]);

        assert_eq!(sanitized.len(), 2);
        assert_eq!(sanitized[0].id, BASE_PROMPT_ID);
        assert_eq!(sanitized[0].template, "first");
        assert_eq!(sanitized[1].id, SELECTED_TEXT_ADDON_ID);
        assert_eq!(sanitized[1].template.chars().count(), addon_limit);
    }

    #[test]
    fn sanitize_prompt_overrides_truncates_to_each_block_limit() {
        let base_limit = block_max_chars(BASE_PROMPT);
        let long_base = "y".repeat(MAX_OVERRIDE_CHARS + 500);
        let long_thought = "z".repeat(PROMPT_MAX_CHARS + 500);
        let sanitized = sanitize_prompt_overrides(vec![
            override_item(BASE_PROMPT_ID, &long_base),
            override_item(THOUGHT_AWARE_RULES_ID, &long_thought),
        ]);

        assert_eq!(sanitized.len(), 2);
        assert_eq!(sanitized[0].template.chars().count(), base_limit);
        assert_eq!(sanitized[1].template.chars().count(), PROMPT_MAX_CHARS);
        assert!(base_limit > PROMPT_MAX_CHARS);
        assert!(base_limit <= MAX_OVERRIDE_CHARS);
        assert_eq!(block_max_chars(THOUGHT_AWARE_RULES), PROMPT_MAX_CHARS);
        assert_eq!(block_max_chars(SELECTED_TEXT_ADDON), PROMPT_MAX_CHARS);
    }

    #[test]
    fn sanitize_prompt_overrides_keeps_declared_order() {
        let sanitized = sanitize_prompt_overrides(vec![
            override_item(THOUGHT_AWARE_RULES_ID, "b"),
            override_item(BASE_PROMPT_ID, "a"),
        ]);

        assert_eq!(sanitized.len(), 2);
        assert_eq!(sanitized[0].id, THOUGHT_AWARE_RULES_ID);
        assert_eq!(sanitized[1].id, BASE_PROMPT_ID);
    }
}
