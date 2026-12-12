use crate::progress::Status;
use anyhow::{Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use dq_app::{App, Remote, SECTION_CHARS};
use dq_core::DocsetId;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "dq", version, about = "Offline docs search for you and your AI")]
struct Cli {
    #[arg(long, global = true, env = "DQ_DATA", help = "Data directory [default: ~/.local/share/dq]")]
    data: Option<PathBuf>,
    #[arg(long, global = true, help = "Print JSON (search, read, list, catalog)")]
    json: bool,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Download and install docsets from DevDocs")]
    Install {
        #[arg(
            required_unless_present = "project",
            help = "Docset names, slugs or aliases, e.g. rust python~3.13 js"
        )]
        names: Vec<String>,
        #[arg(
            long,
            help = "Also install the docs for the project in the current folder, in the versions it uses"
        )]
        project: bool,
    },
    #[command(about = "Add your own docs: a folder with Markdown or HTML files, or an llms.txt URL")]
    Add {
        #[arg(help = "Folder with .md, .mdx or .html files, or a URL of llms.txt or llms-full.txt")]
        source: String,
        #[arg(long, help = "Docset name [default: the folder name]")]
        name: Option<String>,
    },
    #[command(about = "Search the DevDocs catalog of docsets")]
    Catalog {
        query: Option<String>,
        #[arg(long, help = "Download the catalog again")]
        refresh: bool,
    },
    #[command(about = "Update installed docsets from DevDocs")]
    Update,
    #[command(about = "Turn semantic search on or off (off by default)")]
    Semantic {
        #[arg(value_enum)]
        state: Option<Switch>,
        #[arg(long, help = "Model for semantic search [default: minishlab/potion-retrieval-32M]")]
        model: Option<String>,
    },
    #[command(about = "Import a DevDocs docset from a directory with index.json and db.json")]
    Import { slug: String, dir: PathBuf },
    #[command(about = "Show the installed docsets")]
    List,
    #[command(about = "Run the MCP server on stdin/stdout for AI agents")]
    Mcp,
    #[command(about = "Open the terminal interface (default in a terminal)")]
    Tui,
    #[command(about = "Pick docsets and options in the terminal interface")]
    Setup,
    #[command(about = "Search symbols and docs text")]
    Search {
        #[arg(required = true, help = "Symbol or words; put a docset name first to search only that docset")]
        query: Vec<String>,
        #[arg(short, long = "docset", help = "Search only in this docset (repeat for more)")]
        docsets: Vec<String>,
        #[arg(short, long, default_value_t = 10, help = "Maximum number of results per group")]
        limit: usize,
        #[arg(short, long, help = "Print the text of each section as Markdown")]
        text: bool,
    },
    #[command(about = "Print an agent skill (SKILL.md) that teaches an agent to use dq")]
    Skill,
    #[command(about = "Print a page or one section as Markdown")]
    Read {
        #[arg(help = "Path from a search result, e.g. rust/std/vec/struct.vec#method.push")]
        target: String,
    },
}

fn default_data() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").context("HOME not set; pass --data")?;
    Ok(PathBuf::from(home).join(".local/share/dq"))
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Switch {
    On,
    Off,
}

fn remote() -> Remote {
    let catalog = std::env::var("DQ_DEVDOCS_URL").unwrap_or_else(|_| Remote::devdocs().catalog_url);
    let docs = std::env::var("DQ_DEVDOCS_DOCS_URL").unwrap_or_else(|_| Remote::devdocs().docs_url);
    let remote = Remote::new(&catalog, &docs);
    match std::env::var("DQ_MODELS_URL") {
        Ok(url) => remote.with_models(&url),
        Err(_) => remote,
    }
}

fn model_spec(name: Option<&str>) -> Result<dq_embed::ModelSpec> {
    let known = dq_embed::known_models();
    let Some(name) = name else { return Ok(dq_embed::default_model()) };
    if let Some(spec) = known.iter().find(|m| m.repo == name) {
        return Ok(spec.clone());
    }
    if let Some((repo, rev)) = name.split_once('@') {
        return Ok(dq_embed::ModelSpec::new(repo, rev));
    }
    let names: Vec<_> = known.iter().map(|m| m.repo.as_str()).collect();
    anyhow::bail!("unknown model `{name}`. Use one of: {}, or <repo>@<revision>", names.join(", "))
}

fn print_results(res: &dq_app::SearchResults) {
    if !res.symbols.is_empty() {
        println!("Symbols:");
        for e in &res.symbols {
            println!("  {:<40} {}/{}  [{}]", e.name, e.docset, e.path, e.kind);
        }
    }
    if !res.chunks.is_empty() {
        println!("Docs:");
        for h in &res.chunks {
            println!("  {:>6.2}  {}/{}  {}", h.score, h.docset, h.path, h.headings.join(" › "));
        }
    }
}

fn print_json(value: &impl serde::Serialize) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn size(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}

pub async fn run() -> Result<ExitCode> {
    let cli = Cli::parse();
    let data = match cli.data {
        Some(d) => d,
        None => default_data()?,
    };
    let cmd = match cli.cmd {
        Some(cmd) => cmd,
        None if std::io::stdout().is_terminal() => Cmd::Tui,
        None => {
            Cli::command().print_help()?;
            return Ok(ExitCode::SUCCESS);
        }
    };
    if let Cmd::Skill = cmd {
        print!("{}", include_str!("skill.md"));
        return Ok(ExitCode::SUCCESS);
    }
    let app = App::open(&data)?;
    let old = app.convertible()?;
    if !old.is_empty() {
        let names: Vec<String> = old.iter().map(|d| d.to_string()).collect();
        eprintln!("dq: converting {} to the new data format", names.join(", "));
        if let Err(e) = app.migrate().await {
            eprintln!("dq: {e:#}");
        }
    }
    match cmd {
        Cmd::Skill => unreachable!(),
        Cmd::Tui => dq_tui::run(app, remote(), false).await?,
        Cmd::Setup => dq_tui::run(app, remote(), true).await?,
        Cmd::Import { slug, dir } => {
            let s = app.import_devdocs_dir(&slug, &dir).await?;
            println!("imported {slug}: {} entries, {} pages, {} chunks", s.entries, s.pages, s.chunks);
        }
        Cmd::Install { mut names, project } => {
            let remote = remote();
            let status = Status::new();
            let app = app.with_progress(status.sink());
            if project {
                let catalog = app.catalog(&remote, false).await.inspect_err(|_| status.finish())?;
                let found = dq_app::suggest(&std::env::current_dir()?, &catalog);
                if found.is_empty() {
                    status.finish();
                    eprintln!("dq: no known project files in this folder");
                }
                let installed = app.installed()?;
                for slug in found {
                    if installed.iter().any(|d| d.as_str() == slug) {
                        status.println(format!("{slug} is already installed"));
                    } else if !names.contains(&slug) {
                        names.push(slug);
                    }
                }
            }
            let total = names.len();
            for (n, name) in names.iter().enumerate() {
                status.count(n + 1, total);
                let r = app.install(&remote, name).await;
                let r = r.inspect_err(|_| status.finish())?;
                status.println(format!(
                    "Installed {} ({}): {} symbols, {} pages",
                    r.docset.title(),
                    r.docset.id,
                    r.stats.entries,
                    r.stats.pages
                ));
            }
            status.finish();
        }
        Cmd::Semantic { state, model } => match state {
            None => match app.semantic_model()? {
                Some(m) => println!("Semantic search is on ({m})"),
                None => println!("Semantic search is off. Turn it on with: dq semantic on"),
            },
            Some(Switch::Off) => {
                app.disable_semantic()?;
                println!("Semantic search is off. The model and the vectors are deleted.");
            }
            Some(Switch::On) => {
                let spec = model_spec(model.as_deref())?;
                eprintln!("Turning on semantic search with {}", spec.repo);
                let status = Status::new();
                let app = app.with_progress(status.sink());
                let r = app.enable_semantic(&remote(), &spec).await;
                status.finish();
                let r = r?;
                println!(
                    "Semantic search is on ({}): {} sections in {} docsets",
                    spec.repo, r.chunks, r.docsets
                );
            }
        },
        Cmd::Update => {
            let status = Status::new();
            let app = app.with_progress(status.sink());
            let r = app.update(&remote()).await;
            status.finish();
            let r = r?;
            for d in &r.updated {
                println!("Updated {d}");
            }
            for d in &r.current {
                println!("{d} is up to date");
            }
            for d in &r.skipped {
                println!("{d} is not in the DevDocs catalog (imported from a directory)");
            }
            for (d, e) in &r.failed {
                eprintln!("dq: could not update {d}: {e}");
            }
            if !r.failed.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Cmd::Catalog { query, refresh } => {
            let catalog = app.catalog(&remote(), refresh).await?;
            let installed = app.installed()?;
            let items = catalog.search(query.as_deref().unwrap_or(""), usize::MAX);
            if cli.json {
                let rows: Vec<_> = items
                    .iter()
                    .map(|item| {
                        let d = item.to_docset();
                        serde_json::json!({
                            "slug": item.slug,
                            "name": d.name,
                            "release": d.release,
                            "size": item.db_size,
                            "installed": installed.iter().any(|i| i.as_str() == item.slug),
                        })
                    })
                    .collect();
                print_json(&rows)?;
                return Ok(ExitCode::SUCCESS);
            }
            for item in items {
                let mark = if installed.iter().any(|d| d.as_str() == item.slug) { '*' } else { ' ' };
                println!(
                    "{mark} {:<24} {:<36} {:>9}",
                    item.slug,
                    item.to_docset().title(),
                    size(item.db_size)
                );
            }
        }
        Cmd::Mcp => dq_mcp::serve_stdio(app, remote()).await?,
        Cmd::List if cli.json => print_json(&app.docsets()?)?,
        Cmd::List => {
            for d in app.docsets()? {
                match &d.source {
                    Some(src) => println!("{:<24} {}  ({src})", d.id, d.title()),
                    None => println!("{:<24} {}", d.id, d.title()),
                }
            }
        }
        Cmd::Add { source, name } => {
            let r = if source.starts_with("http://") || source.starts_with("https://") {
                let status = Status::new();
                let app = app.with_progress(status.sink());
                let r = app.add_url(&source, name.as_deref()).await;
                status.finish();
                r?
            } else {
                app.add(std::path::Path::new(&source), name.as_deref()).await?
            };
            println!(
                "Added {} ({}): {} symbols, {} pages",
                r.docset.title(),
                r.docset.id,
                r.stats.entries,
                r.stats.pages
            );
        }
        Cmd::Search { query, docsets, limit, text } => {
            let old: Vec<String> = app.outdated()?.iter().map(|d| d.to_string()).collect();
            if !old.is_empty() {
                eprintln!("dq: {} use an old data format. Run: dq update", old.join(", "));
            }
            let query = query.join(" ");
            let docsets: Vec<_> = docsets.into_iter().map(DocsetId::new).collect();
            let res = app.search(&query, &docsets, limit).await?;
            if res.is_empty() {
                eprintln!("dq: no results for `{query}`. Run `dq list` to see installed docsets.");
            }
            if cli.json {
                print_json(&res.to_json(SECTION_CHARS))?;
            } else if text {
                print!("{}", res.to_markdown(SECTION_CHARS));
            } else {
                print_results(&res);
            }
            if res.is_empty() {
                return Ok(ExitCode::FAILURE);
            }
        }
        Cmd::Read { target } => {
            let Some((docset, path)) = target.split_once('/') else {
                anyhow::bail!("give a path from `dq search`, e.g. rust/std/vec/struct.vec#method.push");
            };
            let id = DocsetId::new(docset);
            let Some(text) = app.read(&id, path)? else {
                anyhow::bail!("no page `{path}` in docset `{docset}`. Run `dq search` to find a path");
            };
            if cli.json {
                let title = app.page(&id, path)?.map(|p| p.title).unwrap_or_default();
                print_json(&serde_json::json!({ "path": target, "title": title, "markdown": text }))?;
            } else {
                println!("{}", dq_app::quoted(&target, &text));
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
