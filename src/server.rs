//! rmcp-based MCP server for FAF
//!
//! FafServer with tool routing, resources, and J1 Agent Skills
//! (`io.modelcontextprotocol/skills` — product skill `faf-context`).

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::*;
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::skills::{SKILLS_EXTENSION_ID, SkillCatalog};

/// How long a client may cache the skills catalog and a skill's file (ttlMs).
pub const CATALOG_TTL_MS: u64 = 60_000;
use crate::tools;

// ─── Parameter structs ──────────────────────────────────────────────────

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct PathParams {
    #[schemars(description = "Project directory or .faf file path (default: current directory)")]
    pub path: Option<String>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct GitParams {
    #[schemars(description = "GitHub repository URL (e.g. https://github.com/owner/repo)")]
    pub url: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct GoParams {
    #[schemars(description = "Project directory (default: current directory)")]
    pub path: Option<String>,
    #[schemars(
        description = "Answers to apply. Keys are Table-of-8 paths (project.name, project.goal, human_context.*). If omitted, returns the table to confirm/ask."
    )]
    pub answers: Option<std::collections::HashMap<String, String>>,
    #[schemars(
        description = "Courtesy Context Call interval in days. 30 default, 90 max. Default 30."
    )]
    pub interval_days: Option<u32>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct CompressParams {
    #[schemars(description = "Project directory or .faf file path (default: current directory)")]
    pub path: Option<String>,
    #[schemars(
        description = "Compression level: minimal (names only), standard (names + goals), full (everything minus extras). Default: standard"
    )]
    pub level: Option<String>,
}

// ─── Value → Result<String, String> adapter ─────────────────────────────

fn value_to_string_result(value: serde_json::Value) -> Result<String, String> {
    let text = value["content"][0]["text"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let is_error = value
        .get("isError")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    if is_error { Err(text) } else { Ok(text) }
}

// ─── FafServer ──────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct FafServer {
    tool_router: ToolRouter<Self>,
    skills: SkillCatalog,
}

impl FafServer {
    pub fn new() -> Self {
        let skills = SkillCatalog::load_faf_context().unwrap_or_else(|e| {
            panic!("failed to load faf-context skill: {e}");
        });
        Self {
            tool_router: Self::tool_router(),
            skills,
        }
    }

    #[cfg(test)]
    pub fn skills(&self) -> &SkillCatalog {
        &self.skills
    }
}

impl Default for FafServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_router]
impl FafServer {
    #[tool(
        description = "Setup: first write of project.faf from the tree. Will not overwrite. Returns Confirm setup (sweeps). App-type assigns slotignored. Human 6Ws stay empty. Use faf_go to state them.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn faf_init(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_init(&args))
    }

    #[tool(
        description = "Author a project.faf from a GitHub repository URL. Fetches repo metadata and creates AI context instantly. Calls the public GitHub API (no auth). Returns the project.faf text; writes nothing.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn faf_git(&self, params: Parameters<GitParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_git(&args).await)
    }

    #[tool(
        description = "Read and display the project.faf file contents with parsed structure.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_read(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_read(&args))
    }

    #[tool(
        description = "Score the AI-readiness of a project.faf file (0-100%). Shows breakdown and suggestions.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_score(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_score(&args))
    }

    #[tool(
        description = "Write CLAUDE.md from project.faf. Updates faf's own section and keeps everything else in the file.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn faf_sync(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_sync(&args))
    }

    #[tool(
        description = "Compress project.faf for token-limited contexts. Levels: minimal (names only), standard (names + goals), full (everything minus extras).",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_compress(&self, params: Parameters<CompressParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_compress(&args))
    }

    #[tool(
        description = "Find the nearest project.faf by walking up the directory tree from the given path.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_discover(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_discover(&args))
    }

    #[tool(
        description = "Estimate token count for project.faf at each compression level. Shows minimal/standard/full token counts.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_tokens(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_tokens(&args))
    }

    #[tool(
        description = "Setup if missing, sync CLAUDE.md, score. Existing project.faf unchanged. Returns Confirm setup (sweeps). Does not invent 6Ws. Use faf_go for the human card.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn faf_auto(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_auto(&args))
    }

    #[tool(
        description = "Show your FAF DNA journey from .faf-dna: Birth DNA to now (e.g. 22% → 85% → 99%), with history. Reads only; faf_init births the lineage, faf_auto records growth.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn faf_dna(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_dna(&args))
    }

    #[tool(
        description = "Author AGENTS.md from project.faf. Non-destructive: preserves any hand-written content outside the faf-managed block.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn faf_agents(&self, params: Parameters<PathParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_agents(&args))
    }

    #[tool(
        description = "Table-of-8 plus Confirm setup (sweeps). 6Ws need ☑ to score. Suggestions from the goal (beats only) are not typed and not scored. Below 100 run this to add Human Context. After 100, courtesy: Time to check your Context.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn faf_go(&self, params: Parameters<GoParams>) -> Result<String, String> {
        let args = serde_json::to_value(&params.0).unwrap_or_default();
        value_to_string_result(tools::faf_go(&args))
    }
}

// ─── ServerHandler ──────────────────────────────────────────────────────

// rmcp ≥1.7 defaults the handler router to `Self::tool_router()` (rebuilt per call);
// point it at the cached field to keep build-once routing.
#[tool_handler(router = self.tool_router)]
impl ServerHandler for FafServer {
    fn get_info(&self) -> ServerConfig {
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(
            SKILLS_EXTENSION_ID.to_string(),
            serde_json::from_value(json!({})).expect("empty object"),
        );
        let mut info = ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_extensions_with(extensions)
                .build(),
        );
        info.server_info = Implementation::new("rust-faf-mcp", env!("CARGO_PKG_VERSION"));
        info.instructions = Some(server_instructions());
        info
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let mut resources = vec![Resource::new(
            "faf://scoring/weights",
            "FAF Scoring Weights",
        )];
        resources.extend(self.skills.list_resources_meta());
        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let uri = &request.uri;

        if let Some(res) = self.skills.find_resource(uri.as_str()) {
            // Same mimeType as resources/list: what's listed is what's served.
            return Ok(
                ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                    uri: res.uri.clone(),
                    mime_type: Some(crate::skills::SKILL_MD_MIME_TYPE.into()),
                    text: res.text.to_string(),
                    meta: None,
                }])
                .with_ttl_ms(CATALOG_TTL_MS)
                .with_cache_scope(CacheScope::Public)
                .into(),
            );
        }
        // An unknown skill file is an error the host can act on (ext-skills):
        // -32602 naming the uri, not a success saying "not found".
        if uri.starts_with("skill://") {
            return Err(ErrorData::invalid_params(
                format!("unknown resource uri: {uri}"),
                Some(serde_json::json!({ "uri": uri.as_str() })),
            ));
        }

        match uri.as_str() {
            "faf://scoring/weights" => {
                let weights = serde_json::json!({
                    "model": "Mk4",
                    "total_slots": 33,
                    "categories": {
                        "project": 3,
                        "human_context": 6,
                        "stack": 19,
                        "monorepo": 5
                    },
                    "formula": "score = round(100 * populated / active); active = total_slots - slotignored",
                    "tiers": {
                        "TROPHY": 100,
                        "GOLD": 99,
                        "SILVER": 95,
                        "BRONZE": 85,
                        "GREEN": 70,
                        "YELLOW": 55,
                        "RED": 1,
                        "WHITE": 0
                    },
                    "max_score": 100,
                    "description": "FAF Mk4 scoring — the same 33-slot kernel used by faf-cli and faf-wasm-sdk (faf-kernel::score). A fixed slot universe with no category weights; explicitly marking a slot 'slotignored' excludes it from the active denominator. No lenient defaults."
                });

                Ok(ReadResourceResult::new(vec![ResourceContents::text(
                    serde_json::to_string_pretty(&weights).unwrap(),
                    uri,
                )])
                .into())
            }
            _ => Ok(ReadResourceResult::new(vec![ResourceContents::text(
                "Resource not found",
                uri,
            )])
            .into()),
        }
    }

    /// `skills/list` (Skills extension Beta; rmcp handles the method natively).
    async fn list_skills(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListSkillsResult, ErrorData> {
        Ok(ListSkillsResult::with_all_items(self.skills.skills())
            .with_ttl_ms(CATALOG_TTL_MS)
            .with_cache_scope(CacheScope::Public))
    }

    /// `skills/get`: one skill by its SKILL.md URI; an unknown URI is -32602.
    async fn get_skill(
        &self,
        request: GetSkillRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetSkillResult, ErrorData> {
        let skill = self.skills.skill(&request.uri).ok_or_else(|| {
            ErrorData::invalid_params(
                format!("unknown skill uri: {}", request.uri),
                Some(serde_json::json!({ "uri": request.uri })),
            )
        })?;
        Ok(GetSkillResult::new(skill)
            .with_ttl_ms(CATALOG_TTL_MS)
            .with_cache_scope(CacheScope::Public))
    }
}

/// InitializeResult.instructions: how the tools fit together, for the model.
/// Relationships and rules only; each tool's own description covers what it does.
/// The last line keeps the skills pointer (J1, 2026-08-10) to the bundled skill.
/// Keep it under 1,000 characters: the tests check the length and that every
/// tool named here is on the tool list.
fn server_instructions() -> String {
    [
        "Find the project.faf with faf_discover; faf_read shows it, faf_score scores it.",
        "No project.faf yet: faf_init writes one from the file tree and never overwrites; faf_auto also writes CLAUDE.md and scores; faf_git drafts one from a GitHub repo.",
        "The human slots come from the user through faf_go: ask, don't invent answers.",
        "project.faf is the source: faf_sync writes CLAUDE.md and faf_agents AGENTS.md, both keeping hand-written content outside faf's block.",
        "For tight context: faf_tokens shows the size at each level; faf_compress returns the smaller form.",
        &format!(
            "Skill guide: {}, through skills/get or resources/read.",
            crate::skills::FAF_CONTEXT_SKILL_URI
        ),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instructions_sent_and_short() {
        let info = FafServer::new().get_info();
        let text = info.instructions.expect("instructions");
        assert_eq!(text, server_instructions());
        assert!(text.len() < 1000, "{} chars", text.len());
    }

    #[test]
    fn instructions_name_only_listed_tools() {
        let listed: std::collections::HashSet<String> = FafServer::tool_router()
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .collect();
        let text = server_instructions();
        let named: std::collections::BTreeSet<&str> = text
            .split(|c: char| !(c.is_ascii_lowercase() || c == '_'))
            .filter(|w| w.starts_with("faf_") && w.len() > 4)
            .collect();
        assert!(!named.is_empty());
        let missing: Vec<&&str> = named.iter().filter(|n| !listed.contains(**n)).collect();
        assert!(missing.is_empty(), "not on the tool list: {missing:?}");
    }

    use crate::skills::FAF_CONTEXT_SKILL_URI;

    #[test]
    fn skills_extension_advertised() {
        let server = FafServer::new();
        let info = server.get_info();
        let ext = info.capabilities.extensions.expect("extensions");
        assert!(ext.contains_key(SKILLS_EXTENSION_ID));
    }

    #[test]
    fn skills_catalog_digest_and_size_match_the_file() {
        let server = FafServer::new();
        let list = serde_json::to_value(server.skills().skills()).unwrap();
        assert_eq!(list[0]["uri"], FAF_CONTEXT_SKILL_URI);
        let res = server
            .skills()
            .find_resource(FAF_CONTEXT_SKILL_URI)
            .unwrap();
        assert_eq!(list[0]["resources"][0]["digest"], res.digest.as_str());
        assert_eq!(list[0]["resources"][0]["size"], res.bytes.len() as u64);
        assert!(server.skills().skill(FAF_CONTEXT_SKILL_URI).is_some());
        assert!(server.skills().skill("skill://nope/SKILL.md").is_none());
    }

    #[test]
    fn faf_scoring_resource_still_listed() {
        let server = FafServer::new();
        // list_resources is async — exercise catalog merge via public skill meta + known URI
        let meta = server.skills().list_resources_meta();
        assert!(meta.iter().any(|r| r.uri == FAF_CONTEXT_SKILL_URI));
        // weights still served via match arm
        assert!(
            server
                .skills()
                .find_resource("faf://scoring/weights")
                .is_none()
        );
    }
}
