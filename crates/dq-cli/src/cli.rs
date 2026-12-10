use crate::App;
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dq_core::DocsetId;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dq", version, about = "Offline docs search for you and your AI")]
struct Cli {
    #[arg(long, global = true, env = "DQ_DATA", help = "Data directory [default: ~/.local/share/dq]")]
    data: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Import a DevDocs docset from a directory with index.json and db.json")]
    Import { slug: String, dir: PathBuf },
    #[command(about = "Show the installed docsets")]
    List,
    #[command(about = "Search symbols and docs text")]
    Search {
        query: String,
        #[arg(short, long = "docset", help = "Search only in this docset (repeat for more)")]
        docsets: Vec<String>,
        #[arg(short, long, default_value_t = 10, help = "Maximum number of results per group")]
        limit: usize,
    },
}

fn default_data() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").context("HOME not set; pass --data")?;
    Ok(PathBuf::from(home).join(".local/share/dq"))
}

pub async fn run() -> Result<()> {
    let cli = Cli::parse();
    let data = match cli.data {
        Some(d) => d,
        None => default_data()?,
    };
    let app = App::open(&data)?;
    match cli.cmd {
        Cmd::Import { slug, dir } => {
            let s = app.import_devdocs_dir(&slug, &dir).await?;
            println!("imported {slug}: {} entries, {} pages, {} chunks", s.entries, s.pages, s.chunks);
        }
        Cmd::List => {
            for d in app.installed()? {
                println!("{d}");
            }
        }
        Cmd::Search { query, docsets, limit } => {
            let docsets: Vec<_> = docsets.into_iter().map(DocsetId::new).collect();
            let res = app.search(&query, &docsets, limit).await?;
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
    }
    Ok(())
}
