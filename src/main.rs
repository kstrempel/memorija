mod args;
mod cli;
mod dream;
mod inspect;
mod ops;
mod paths;
mod root;
mod search;
mod serve;
#[cfg(test)]
mod testutil;
mod versions;
mod web;

use args::MemoryArgs;
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, PromptMessage, Role},
    prompt, prompt_handler, prompt_router, tool, tool_handler, tool_router,
};

#[derive(Debug, Clone)]
pub struct Memorija {
    root: std::path::PathBuf,
}

/// The `memory` tool's description, shown to the model: recall, capture,
/// organization, search, and the commands.
pub const MEMORY_TOOL_DESCRIPTION: &str = "Persistent memory files for the user and their work across sessions. \
RECALL - For non-trivial tasks, view `/memories` at the start of a session or when \
picked up mid-session, and read what's relevant before working. Consult memory before \
answering anything about the user's past work, preferences, or projects. \
CAPTURE - Continuously record durable, work-relevant facts as they surface: the user's \
role, preferences and conventions (tools, style, how they like work done); what each \
project is and how it's built; decisions made and why; people, systems and open threads. \
Recording a memory is a background action: do it without asking and never announce it in \
your reply. Record a durable fact even if it surfaces during a trivial exchange. Never \
store secrets, credentials, or sensitive personal data; skip one-off task details. \
ORGANIZE - `/memories/about/` holds who the user is (role, preferences, conventions, \
ongoing context); `/memories/projects/<name>/` holds per-project knowledge (overview, \
decisions, open threads); `/memories/sessions/YYYY-MM.md` is a brief running log of work \
done, a few lines appended per month. Update existing memories instead of duplicating them. \
SEARCH - `search` finds memories by meaning rather than by name: pass a `query` and a \
`path` to scope it, and it returns the most relevant files with an excerpt. Use it to \
recall what you know about a topic when you do not know which file holds it. \
MECHANICS - Paths are relative to the memory root; a leading `/memories` prefix is optional. \
Commands: `view` shows a file with 1-based line numbers (optional `view_range: [start, end]`, \
end `-1` means through the end of the file) or recursively lists a directory; `create` writes \
or overwrites a file (`file_text`); `str_replace` replaces a unique `old_str` with `new_str` \
(omit `new_str` to delete the matched text); `insert` adds `insert_text` after line \
`insert_line` (0 = top of file); `delete` removes a file or directory recursively; `rename` \
moves the target to `new_path`; `describe` sets a file's description; `search` finds files by \
meaning for a `query`. \
DESCRIPTIONS - A file may carry a short `description` of what it is, shown to the user on \
the Files screen and on directory listings. Set it with `describe` (path + description), or \
pass `description` on `create`, `str_replace`, or `insert`; a mutation that omits it keeps \
the file's current description. Descriptions are recorded with versions, so a file's earlier \
descriptions remain in its history. \
MESSAGES - Every change carries a short `message` of what it did, shown with the version \
timeline so the user can see why a file changed. `create`, `str_replace`, `insert`, and \
`restore` require a `message`: a single line of a few words on what changed and why (for \
example `logged the favicon fix`), not a restatement of the content. `describe` uses its \
`description` instead. \
VERSIONS - Every change to a memory file (`create`, `str_replace`, `insert`, `restore`) is \
recorded as a numbered version. `history` shows a file's change timeline (version, time, \
cause, change summary). `view` with `version: N` reads the file's past content as of \
version N. `restore` with `version: N` reverts the file to a past version by recording \
a new version — history is never rewritten, so a restore is itself undoable. \
Recoverable failures are reported as error results you can \
retry with corrected arguments.";

#[tool_router]
impl Memorija {
    pub fn new(root: std::path::PathBuf) -> Self {
        Self { root }
    }

    #[tool(description = MEMORY_TOOL_DESCRIPTION)]
    async fn memory(
        &self,
        Parameters(args): Parameters<MemoryArgs>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        Ok(match ops::run(&self.root, &args) {
            Ok(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
            Err(message) => CallToolResult::error(vec![ContentBlock::text(message)]),
        })
    }
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for Memorija {
    fn get_info(&self) -> rmcp::model::ServerConfig {
        rmcp::model::ServerConfig::new(
            rmcp::model::ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .enable_resources()
                .build(),
        )
    }

    async fn list_resources(
        &self,
        _request: Option<rmcp::model::PaginatedRequestParams>,
        _context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::ListResourcesResult, rmcp::ErrorData> {
        Ok(rmcp::model::ListResourcesResult::with_all_items(vec![
            dream::resource(),
        ]))
    }

    async fn read_resource(
        &self,
        request: rmcp::model::ReadResourceRequestParams,
        _context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::ReadResourceResponse, rmcp::ErrorData> {
        match dream::resource_text(&request.uri) {
            Some(text) => {
                let contents = rmcp::model::ResourceContents::text(text, dream::RESOURCE_URI)
                    .with_mime_type("text/markdown");
                Ok(rmcp::model::ReadResourceResult::new(vec![contents]).into())
            }
            None => Err(rmcp::ErrorData::resource_not_found(
                format!("unknown resource `{}`", request.uri),
                None,
            )),
        }
    }
}

#[prompt_router]
impl Memorija {
    /// Fetch memorija's memory-consolidation procedure and run it.
    #[prompt(name = "dream", description = dream::PROMPT_DESCRIPTION)]
    async fn dream(&self, Parameters(args): Parameters<dream::DreamArgs>) -> Vec<PromptMessage> {
        vec![PromptMessage::new_text(
            Role::User,
            dream::prompt_text(args.scope.as_deref()),
        )]
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let parsed = cli::parse_cli();
    let cli_root = parsed.root.as_deref();
    match parsed.command {
        cli::Command::Serve(args) => match serve::run_server(cli_root, args.transport()).await {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Error: {error}");
                std::process::ExitCode::FAILURE
            }
        },
        cli::Command::Web(args) => match web::run_web(cli_root, &args).await {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Error: {error}");
                std::process::ExitCode::FAILURE
            }
        },
        command => match inspect::run(cli_root, &command) {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                std::process::ExitCode::FAILURE
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tool_description_documents_search() {
        assert!(
            MEMORY_TOOL_DESCRIPTION.contains("`search`"),
            "the description names the search command"
        );
        assert!(
            MEMORY_TOOL_DESCRIPTION.contains("meaning rather than by name"),
            "the description explains that search matches by meaning"
        );
    }

    #[test]
    fn the_dream_prompt_is_listed_with_a_description_and_scope() {
        let prompts = Memorija::prompt_router().list_all();
        let dream = prompts
            .iter()
            .find(|prompt| prompt.name == "dream")
            .expect("the dream prompt is listed");
        let description = dream.description.as_deref().unwrap_or("");
        assert!(
            description.contains("memory-consolidation procedure"),
            "{description}"
        );
        assert!(
            dream
                .arguments
                .as_ref()
                .is_some_and(|args| args.iter().any(|arg| arg.name == "scope")),
            "the prompt declares a scope argument"
        );
    }

    #[test]
    fn the_server_advertises_tools_prompts_and_resources() {
        let info = Memorija::new(std::path::PathBuf::from("/unused")).get_info();
        assert!(info.capabilities.tools.is_some(), "tools capability");
        assert!(info.capabilities.prompts.is_some(), "prompts capability");
        assert!(
            info.capabilities.resources.is_some(),
            "resources capability"
        );
    }
}
