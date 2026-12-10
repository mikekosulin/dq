use dq_app::{App, Remote};
use dq_core::DocsetId;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ErrorData, ServerHandler, ServiceExt, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use std::fmt::Write;
use std::sync::Arc;

const SECTION_CHARS: usize = 2000;
const DEFAULT_LIMIT: usize = 8;

const INSTRUCTIONS: &str = "dq searches offline documentation (DevDocs docsets) on this computer. \
Call search_docs before you use an API that you are not sure about. \
Use get_page to read a full page from a search result. \
Use list_docsets to see which docsets are installed. \
If a needed docset is missing, find it with find_docsets and install it with install_docset.";

#[derive(Clone)]
pub struct DqServer {
    app: Arc<App>,
    remote: Remote,
    tool_router: ToolRouter<Self>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct SearchArgs {
    #[schemars(description = "Symbol name or words, e.g. `Vec::push` or `remove last element`")]
    pub query: String,
    #[schemars(description = "Search only in these docsets, e.g. [\"rust\"]. Empty: all installed docsets")]
    #[serde(default)]
    pub docsets: Vec<String>,
    #[schemars(description = "Maximum results per group (default 8)")]
    pub limit: Option<usize>,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct PageArgs {
    #[schemars(description = "Docset slug from a search result, e.g. `rust`")]
    pub docset: String,
    #[schemars(description = "Page path from a search result, e.g. `std/vec/struct.vec#method.push`")]
    pub path: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct NoArgs {}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct FindArgs {
    #[schemars(description = "Name, slug or alias, e.g. `python`, `react~18`, `js`. Empty: all docsets")]
    #[serde(default)]
    pub query: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
pub struct InstallArgs {
    #[schemars(description = "Docset name, slug or alias from find_docsets, e.g. `python~3.13`")]
    pub name: String,
}

fn internal(e: anyhow::Error) -> ErrorData {
    ErrorData::internal_error(format!("{e:#}"), None)
}

fn cut(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((i, _)) => &text[..i],
        None => text,
    }
}

#[tool_router]
impl DqServer {
    pub fn new(app: Arc<App>, remote: Remote) -> Self {
        Self { app, remote, tool_router: Self::tool_router() }
    }

    #[tool(description = "Search installed documentation. Returns matching symbols with their page paths, \
then the best matching sections with their text.")]
    async fn search_docs(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let docsets: Vec<DocsetId> = args.docsets.into_iter().map(DocsetId::new).collect();
        let limit = args.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, 50);
        let res = self.app.search(&args.query, &docsets, limit).await.map_err(internal)?;
        if res.symbols.is_empty() && res.chunks.is_empty() {
            let msg = format!("No results for `{}`. Use list_docsets to see installed docsets.", args.query);
            return Ok(CallToolResult::success(vec![ContentBlock::text(msg)]));
        }
        let mut out = String::new();
        if !res.symbols.is_empty() {
            out.push_str("## Symbols\n");
            for e in &res.symbols {
                let _ = writeln!(out, "- {} ({}): {}/{}", e.name, e.kind, e.docset, e.path);
            }
        }
        if !res.chunks.is_empty() {
            out.push_str("\n## Sections\n");
            for h in &res.chunks {
                let _ = writeln!(out, "\n### {}/{} › {}\n", h.docset, h.path, h.headings.join(" › "));
                out.push_str(cut(&h.text, SECTION_CHARS));
                out.push('\n');
            }
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(out)]))
    }

    #[tool(
        description = "Read a full documentation page as Markdown. Take docset and path from search_docs."
    )]
    async fn get_page(&self, Parameters(args): Parameters<PageArgs>) -> Result<CallToolResult, ErrorData> {
        match self.app.page(&DocsetId::new(&args.docset), &args.path).map_err(internal)? {
            Some(page) => Ok(CallToolResult::success(vec![ContentBlock::text(page.markdown)])),
            None => Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "No page `{}` in docset `{}`. Use search_docs to find a path, or `dq list` for docsets.",
                args.path, args.docset
            ))])),
        }
    }

    #[tool(
        description = "Search the DevDocs catalog of docsets that can be installed. Installed docsets have a `*`."
    )]
    async fn find_docsets(
        &self,
        Parameters(args): Parameters<FindArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let catalog = self.app.catalog(&self.remote, false).await.map_err(internal)?;
        let installed = self.app.installed().map_err(internal)?;
        let items = catalog.search(&args.query, 30);
        if items.is_empty() {
            return Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "No docsets match `{}`.",
                args.query
            ))]));
        }
        let mut out = String::new();
        for item in items {
            let mark = if installed.iter().any(|d| d.as_str() == item.slug) { "* " } else { "" };
            let _ = writeln!(out, "- {mark}{}: {}", item.slug, item.to_docset().title());
        }
        Ok(CallToolResult::success(vec![ContentBlock::text(out)]))
    }

    #[tool(description = "Download a docset from DevDocs and install it. Needs network access once.")]
    async fn install_docset(
        &self,
        Parameters(args): Parameters<InstallArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        match self.app.install(&self.remote, &args.name).await {
            Ok(r) => Ok(CallToolResult::success(vec![ContentBlock::text(format!(
                "Installed {} ({}): {} symbols, {} pages.",
                r.docset.title(),
                r.docset.id,
                r.stats.entries,
                r.stats.pages
            ))])),
            Err(e) => Ok(CallToolResult::error(vec![ContentBlock::text(format!("{e:#}"))])),
        }
    }

    #[tool(description = "List the installed docsets.")]
    async fn list_docsets(&self, Parameters(_): Parameters<NoArgs>) -> Result<CallToolResult, ErrorData> {
        let docsets = self.app.docsets().map_err(internal)?;
        let text = if docsets.is_empty() {
            "No docsets are installed. Use find_docsets and install_docset.".to_string()
        } else {
            docsets.iter().map(|d| format!("- {}: {}", d.id, d.title())).collect::<Vec<_>>().join("\n")
        };
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for DqServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("dq", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

pub async fn serve_stdio(app: App, remote: Remote) -> anyhow::Result<()> {
    let running = DqServer::new(Arc::new(app), remote).serve(rmcp::transport::stdio()).await?;
    running.waiting().await?;
    Ok(())
}
