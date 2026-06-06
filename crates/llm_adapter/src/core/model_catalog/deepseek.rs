use super::helpers::{ModelRegistryVariantContract, capability, variant};

pub(super) fn deepseek_variants() -> Vec<ModelRegistryVariantContract> {
    vec![
        variant(
            "openai_chat",
            "deepseek-v4-pro",
            "deepseek-v4-pro",
            &["deepseek-v4-pro"],
            &[],
            vec![capability(&["text"], &["text", "object", "structured"], true)],
            Some("openai_chat"),
            Some("chat_completions"),
            &["reasoning_supported"],
            Some("DeepSeek V4 Pro"),
        ),
        variant(
            "openai_chat",
            "deepseek-v4-flash",
            "deepseek-v4-flash",
            &["deepseek-v4-flash", "deepseek-chat", "deepseek-reasoner"],
            &["deepseek-r1"],
            vec![capability(&["text"], &["text", "object", "structured"], false)],
            Some("openai_chat"),
            Some("chat_completions"),
            &["reasoning_supported"],
            Some("DeepSeek V4 Flash"),
        ),
    ]
}
