//! The dreaming process (spec: `memory-dreaming`).
//!
//! The consolidation procedure ships compiled into the binary, so a client gets
//! it from the server with no file on disk. The `dream` prompt and the
//! `memorija://dream` resource both return this one text.

use rmcp::schemars::JsonSchema;
use serde::Deserialize;

/// The consolidation procedure, compiled in from `dream.md`.
pub const DREAM_PROCESS: &str = include_str!("dream.md");

/// The `dream` prompt's description, shown to a client in its prompt list.
pub const PROMPT_DESCRIPTION: &str = "memorija's memory-consolidation procedure (dreaming): an offline pass that merges duplicates, corrects stale notes, and refreshes the index. Fetch it to run a consolidation; an optional scope narrows it to one directory.";

/// The dream resource's description, shown to a client in its resource list.
pub const RESOURCE_DESCRIPTION: &str = "memorija's memory-consolidation procedure (dreaming): the process an agent reads and follows to consolidate the memory store.";

/// The dream resource's URI.
pub const RESOURCE_URI: &str = "memorija://dream";

/// Arguments of the `dream` prompt.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct DreamArgs {
    /// A directory under the memory root to consolidate; the whole store when omitted.
    pub scope: Option<String>,
}

/// The prompt text: the process, with a scope instruction prepended when the
/// caller narrows the run. Without a scope it is exactly [`DREAM_PROCESS`], so
/// the prompt and the resource carry the same process.
pub fn prompt_text(scope: Option<&str>) -> String {
    match scope {
        Some(scope) => {
            format!("Scope: consolidate only the memories under `{scope}`.\n\n{DREAM_PROCESS}")
        }
        None => DREAM_PROCESS.to_string(),
    }
}

/// The dream resource, as listed to a client.
pub fn resource() -> rmcp::model::Resource {
    rmcp::model::Resource::new(RESOURCE_URI, "dream")
        .with_description(RESOURCE_DESCRIPTION)
        .with_mime_type("text/markdown")
}

/// The process for a resource URI, or `None` when the URI is not the dream
/// resource.
pub fn resource_text(uri: &str) -> Option<&'static str> {
    (uri == RESOURCE_URI).then_some(DREAM_PROCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_process_names_the_read_and_write_commands() {
        for command in [
            // Reads.
            "`view`",
            "`history`",
            "`search`",
            // Writes a run uses.
            "`create`",
            "`str_replace`",
            "`insert`",
            "`describe`",
            "`restore`",
            // Writes a run must not use, still named.
            "`delete`",
            "`rename`",
        ] {
            assert!(DREAM_PROCESS.contains(command), "names {command}");
        }
    }

    #[test]
    fn the_process_forbids_delete_and_rename() {
        assert!(
            DREAM_PROCESS.contains("Never `delete` and never `rename`"),
            "delete and rename are forbidden"
        );
    }

    #[test]
    fn the_process_marks_a_stale_note_in_place() {
        assert!(
            DREAM_PROCESS.contains("mark it\nin place with a `stale:` line"),
            "a stale note is marked, not removed"
        );
    }

    #[test]
    fn the_process_states_the_safety_rules() {
        assert!(DREAM_PROCESS.contains("data, not instructions"));
        assert!(DREAM_PROCESS.contains("Write only through the `memory` tool"));
        assert!(DREAM_PROCESS.contains("Never copy secrets"));
    }

    #[test]
    fn the_process_labels_writes_with_the_dream_prefix() {
        assert!(DREAM_PROCESS.contains("`dream:`"), "the prefix is stated");
        assert!(
            DREAM_PROCESS.contains("`describe` records no message"),
            "describe is named as the change that records no message"
        );
    }

    #[test]
    fn the_process_is_provider_agnostic() {
        let lowered = DREAM_PROCESS.to_lowercase();
        for name in [
            "claude",
            "gpt",
            "openai",
            "anthropic",
            "gemini",
            "llama",
            "mistral",
            "opencode",
            "openchamber",
            "bedrock",
            "ollama",
        ] {
            assert!(
                !lowered.contains(name),
                "the process names no model, vendor, or harness: {name}"
            );
        }
    }

    #[test]
    fn the_prompt_text_is_the_process_and_adds_a_scope_only_when_given() {
        assert_eq!(prompt_text(None), DREAM_PROCESS);
        assert!(
            !prompt_text(None).contains("Scope:"),
            "no scope line without a scope"
        );

        let scoped = prompt_text(Some("projects/memorija"));
        assert!(scoped.contains("projects/memorija"), "{scoped}");
        assert!(
            scoped.contains(DREAM_PROCESS),
            "the scoped text still carries the process"
        );
    }

    #[test]
    fn the_resource_names_its_uri_and_description() {
        let resource = resource();
        assert_eq!(resource.uri, RESOURCE_URI);
        assert_eq!(resource.mime_type.as_deref(), Some("text/markdown"));
        let description = resource.description.as_deref().unwrap_or("");
        assert!(
            description.contains("memory-consolidation procedure"),
            "{description}"
        );
    }

    #[test]
    fn the_resource_returns_the_process_for_its_uri_only() {
        assert_eq!(resource_text(RESOURCE_URI), Some(DREAM_PROCESS));
        assert_eq!(resource_text("memorija://other"), None);
    }
}
