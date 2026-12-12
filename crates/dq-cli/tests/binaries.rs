use std::path::PathBuf;
use std::process::Command;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures/demo")
}

fn run(bin: &str, data: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new(bin).env("DQ_DATA", data).args(args).output().unwrap();
    assert!(out.status.success(), "{bin} {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn ddq_alias_behaves_like_dq() {
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let ddq = env!("CARGO_BIN_EXE_ddq");

    run(dq, data.path(), &["import", "demo", fixture().to_str().unwrap()]);
    let a = run(dq, data.path(), &["search", "push"]);
    let b = run(ddq, data.path(), &["search", "push"]);
    assert_eq!(a, b);
    assert!(a.contains("Vec::push"), "{a}");
}

#[test]
fn help_uses_invoked_binary_name() {
    let ddq = env!("CARGO_BIN_EXE_ddq");
    let out = Command::new(ddq).arg("--help").output().unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("Usage: ddq"), "{help}");
}

#[test]
fn help_describes_every_command() {
    let out = Command::new(env!("CARGO_BIN_EXE_dq")).arg("--help").output().unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    for line in [
        "Offline docs search for you and your AI",
        "install  Download and install docsets from DevDocs",
        "add      Add your own docs: a folder with Markdown or HTML files, or an llms.txt URL",
        "catalog  Search the DevDocs catalog of docsets",
        "update   Update installed docsets from DevDocs",
        "import   Import a DevDocs docset from a directory with index.json and db.json",
        "list     Show the installed docsets",
        "search   Search symbols and docs text",
        "read     Print a page or one section as Markdown",
        "skill    Print an agent skill (SKILL.md) that teaches an agent to use dq",
        "mcp      Run the MCP server on stdin/stdout for AI agents",
        "tui      Open the terminal interface (default in a terminal)",
    ] {
        let squash = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(squash(&help).contains(&squash(line)), "missing {line:?} in:\n{help}");
    }
}

fn run_with(bin: &str, data: &std::path::Path, server: &dq_testkit::DevDocsServer, args: &[&str]) -> String {
    let out = Command::new(bin)
        .env("DQ_DATA", data)
        .env("DQ_DEVDOCS_URL", &server.url)
        .env("DQ_DEVDOCS_DOCS_URL", &server.url)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{bin} {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn install_then_search_in_two_commands() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let out = run_with(dq, data.path(), &server, &["install", "py", "demo"]);
    assert!(out.contains("Installed Python 3.13.8 (python~3.13)"), "{out}");
    assert!(out.contains("Installed Demo 1.2.3 (demo)"), "{out}");
    assert!(run_with(dq, data.path(), &server, &["search", "push"]).contains("Vec::push"));
    let list = run_with(dq, data.path(), &server, &["list"]);
    assert!(list.contains("python~3.13") && list.contains("Python 3.13.8"), "{list}");
}

#[test]
fn catalog_lists_matching_docsets_and_marks_installed() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    run_with(dq, data.path(), &server, &["install", "react"]);
    let out = run_with(dq, data.path(), &server, &["catalog", "react"]);
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), 2, "{out}");
    assert!(lines[0].starts_with("* react ") && lines[0].contains("React 19.3"), "{out}");
    assert!(lines[1].starts_with("  react~18 "), "{out}");
}

#[test]
fn no_arguments_without_a_terminal_prints_help() {
    let data = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_dq")).env("DQ_DATA", data.path()).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("Usage: dq"));
}

#[test]
fn update_reinstalls_docsets_from_an_older_dq_and_search_warns_before() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    run_with(dq, data.path(), &server, &["install", "demo"]);
    let old = r#"{"id":"demo","name":"Demo","version":null,"release":"1.2.3","attribution":null}"#;
    std::fs::write(data.path().join("docsets/demo.json"), old).unwrap();

    let out = Command::new(dq).env("DQ_DATA", data.path()).args(["search", "push"]).output().unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("dq update"), "{err}");

    let out = run_with(dq, data.path(), &server, &["update"]);
    assert!(out.contains("Updated demo"), "{out}");
    let out = Command::new(dq).env("DQ_DATA", data.path()).args(["search", "push"]).output().unwrap();
    assert!(!String::from_utf8(out.stderr).unwrap().contains("dq update"));
}

#[test]
fn docsets_from_dq_0_1_are_converted_before_the_command() {
    let data = imported();
    let meta_path = data.path().join("docsets/demo.json");
    let mut meta: serde_json::Value = serde_json::from_slice(&std::fs::read(&meta_path).unwrap()).unwrap();
    meta["format"] = 3.into();
    std::fs::write(&meta_path, meta.to_string()).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_dq"))
        .env("DQ_DATA", data.path())
        .args(["search", "push"])
        .output()
        .unwrap();
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{err}");
    assert!(err.contains("converting demo to the new data format"), "{err}");
    assert!(!err.contains("dq update"), "{err}");
    let out = Command::new(env!("CARGO_BIN_EXE_dq"))
        .env("DQ_DATA", data.path())
        .args(["search", "push"])
        .output()
        .unwrap();
    assert!(!String::from_utf8(out.stderr).unwrap().contains("data format"));
}

#[test]
fn semantic_search_is_off_by_default_and_rejects_unknown_models() {
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let out = Command::new(dq).env("DQ_DATA", data.path()).arg("semantic").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("Semantic search is off"));

    let out = Command::new(dq)
        .env("DQ_DATA", data.path())
        .args(["semantic", "on", "--model", "nope/nope"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("minishlab/potion-retrieval-32M"), "{err}");

    let out = Command::new(dq).env("DQ_DATA", data.path()).args(["semantic", "off"]).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("Semantic search is off"));
}

#[test]
fn help_lists_semantic() {
    let out = Command::new(env!("CARGO_BIN_EXE_dq")).arg("--help").output().unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("semantic") && help.contains("Turn semantic search on or off"), "{help}");
}

#[test]
fn install_and_update_report_progress_on_stderr() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let run = |args: &[&str]| {
        let out = Command::new(dq)
            .env("DQ_DATA", data.path())
            .env("DQ_DEVDOCS_URL", &server.url)
            .env("DQ_DEVDOCS_DOCS_URL", &server.url)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stderr).unwrap()
    };
    let err = run(&["install", "demo", "react"]);
    for line in [
        "Downloading the DevDocs catalog",
        "[1/2] demo: downloading db.json",
        "[1/2] demo: indexing 5 sections",
        "[2/2] react: downloading index.json",
    ] {
        assert!(err.contains(line), "missing {line:?} in:\n{err}");
    }

    let old = r#"{"id":"demo","name":"Demo","version":null,"release":"1.2.3","attribution":null}"#;
    std::fs::write(data.path().join("docsets/demo.json"), old).unwrap();
    let err = run(&["update"]);
    assert!(err.contains("Downloading the DevDocs catalog"), "{err}");
    assert!(err.contains("demo: converting pages"), "{err}");
    assert!(!err.contains("react:"), "{err}");
}

fn imported() -> tempfile::TempDir {
    let data = tempfile::tempdir().unwrap();
    run(env!("CARGO_BIN_EXE_dq"), data.path(), &["import", "demo", fixture().to_str().unwrap()]);
    data
}

#[test]
fn read_prints_a_section_or_a_page_from_a_search_result_path() {
    let data = imported();
    let dq = env!("CARGO_BIN_EXE_dq");
    let section = run(dq, data.path(), &["read", "demo/vec#method.push"]);
    assert!(section.contains("Appends an element") && !section.contains("Removes the last"), "{section}");
    assert!(section.starts_with("<doc source=\"demo/vec#method.push\">\n# Vec"), "{section}");
    assert!(section.ends_with("\n</doc>\n"), "{section}");
    let page = run(dq, data.path(), &["read", "demo/vec"]);
    assert!(page.contains("Appends an element") && page.contains("Removes the last"), "{page}");
}

#[test]
fn read_unknown_page_fails_with_a_hint() {
    let data = imported();
    for target in ["demo/nope", "nope"] {
        let out = Command::new(env!("CARGO_BIN_EXE_dq"))
            .env("DQ_DATA", data.path())
            .args(["read", target])
            .output()
            .unwrap();
        assert!(!out.status.success(), "{target}");
        assert!(out.stdout.is_empty(), "{target}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains("dq search"), "{target}: {err}");
    }
}

#[test]
fn search_text_prints_section_text_like_mcp() {
    let data = imported();
    let out = run(env!("CARGO_BIN_EXE_dq"), data.path(), &["search", "push", "--text"]);
    assert!(out.contains("demo/vec#method.push"), "{out}");
    assert!(out.contains("Appends an element to the back of a collection."), "{out}");
}

#[test]
fn search_without_results_exits_with_code_1() {
    let data = imported();
    let out = Command::new(env!("CARGO_BIN_EXE_dq"))
        .env("DQ_DATA", data.path())
        .args(["search", "zzzqqqxxx"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

fn json(data: &std::path::Path, args: &[&str]) -> serde_json::Value {
    let out = run(env!("CARGO_BIN_EXE_dq"), data, args);
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

#[test]
fn search_json_has_symbols_sections_and_sources() {
    let data = imported();
    let v = json(data.path(), &["search", "push", "--json"]);
    assert_eq!(v["symbols"][0]["name"], "Vec::push");
    assert_eq!(v["symbols"][0]["path"], "demo/vec#method.push");
    assert_eq!(v["sections"][0]["path"], "demo/vec#method.push");
    assert_eq!(v["sections"][0]["headings"], serde_json::json!(["Vec", "push"]));
    assert!(v["sections"][0]["text"].as_str().unwrap().contains("Appends an element"));
    assert_eq!(v["docsets"][0]["id"], "demo");
}

#[test]
fn read_and_list_json() {
    let data = imported();
    let v = json(data.path(), &["read", "demo/vec#method.push", "--json"]);
    assert_eq!(v["path"], "demo/vec#method.push");
    assert_eq!(v["title"], "Vec");
    assert!(v["markdown"].as_str().unwrap().contains("Appends an element"));
    assert!(!v["markdown"].as_str().unwrap().contains("<doc"));
    let v = json(data.path(), &["--json", "list"]);
    assert_eq!(v[0]["id"], "demo");
}

#[test]
fn catalog_json_marks_installed_docsets() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    run_with(dq, data.path(), &server, &["install", "react"]);
    let out = run_with(dq, data.path(), &server, &["catalog", "react", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v[0]["slug"], "react");
    assert_eq!(v[0]["installed"], true);
    assert_eq!(v[0]["release"], "19.3");
    assert_eq!(v[1]["slug"], "react~18");
    assert_eq!(v[1]["installed"], false);
}

#[test]
fn skill_prints_an_agent_skill_that_uses_the_cli() {
    let data = tempfile::tempdir().unwrap();
    let out = run(env!("CARGO_BIN_EXE_dq"), data.path(), &["skill"]);
    assert!(out.starts_with("---\nname: dq\ndescription: "), "{out}");
    for cmd in ["dq search", "--text", "dq read", "dq list", "dq install", "--json"] {
        assert!(out.contains(cmd), "missing {cmd:?} in:\n{out}");
    }
}

#[test]
fn add_a_folder_then_search_read_and_list_it() {
    let src = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(src.path().join("guide")).unwrap();
    std::fs::write(src.path().join("guide/setup.md"), "# Setup\n\n## Install\n\nRun make install.\n")
        .unwrap();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");

    let out = run(dq, data.path(), &["add", src.path().to_str().unwrap(), "--name", "notes"]);
    assert!(out.contains("Added notes (notes): 2 symbols, 1 pages"), "{out}");
    let out = run(dq, data.path(), &["search", "notes", "Install"]);
    assert!(out.contains("notes/guide/setup#install"), "{out}");
    let out = run(dq, data.path(), &["read", "notes/guide/setup#install"]);
    assert!(out.contains("Run make install."), "{out}");
    let out = run(dq, data.path(), &["list"]);
    assert!(
        out.contains("notes") && out.contains(src.path().file_name().unwrap().to_str().unwrap()),
        "{out}"
    );
}

#[test]
fn search_json_without_results_prints_empty_lists_and_exits_with_code_1() {
    let data = imported();
    let out = Command::new(env!("CARGO_BIN_EXE_dq"))
        .env("DQ_DATA", data.path())
        .args(["search", "zzzqqqxxx", "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["symbols"], serde_json::json!([]));
    assert_eq!(v["sections"], serde_json::json!([]));
}

#[test]
fn add_an_llms_txt_url() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    let url = format!("{}/llms/llms.txt", server.url);
    let out = run_with(dq, data.path(), &server, &["add", &url, "--name", "acme"]);
    assert!(out.contains("Added Acme (acme)") && out.contains("2 pages"), "{out}");
    let out = run_with(dq, data.path(), &server, &["read", "acme/api/client#connect"]);
    assert!(out.contains("Opens a connection."), "{out}");
}

#[test]
fn install_project_installs_the_docs_for_the_current_folder() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("package.json"), r#"{"dependencies": {"react": "^18.2.0"}}"#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_dq"))
        .current_dir(project.path())
        .env("DQ_DATA", data.path())
        .env("DQ_DEVDOCS_URL", &server.url)
        .env("DQ_DEVDOCS_DOCS_URL", &server.url)
        .args(["install", "--project"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = String::from_utf8(out.stdout).unwrap();
    assert!(out.contains("Installed React 18.3.1 (react~18)"), "{out}");
}

#[test]
fn install_project_skips_docsets_that_are_already_installed() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("package.json"), r#"{"dependencies": {"react": "^18.2.0"}}"#).unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(docs.path().join("a.md"), "# A\n\nText.\n").unwrap();
    let dq = env!("CARGO_BIN_EXE_dq");
    run_with(dq, data.path(), &server, &["add", docs.path().to_str().unwrap(), "--name", "react~18"]);
    let out = Command::new(dq)
        .current_dir(project.path())
        .env("DQ_DATA", data.path())
        .env("DQ_DEVDOCS_URL", &server.url)
        .env("DQ_DEVDOCS_DOCS_URL", &server.url)
        .args(["install", "--project"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = String::from_utf8(out.stdout).unwrap();
    assert!(out.contains("react~18 is already installed"), "{out}");
}
