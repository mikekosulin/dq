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
        "import  Import a DevDocs docset from a directory with index.json and db.json",
        "list    Show the installed docsets",
        "search  Search symbols and docs text",
    ] {
        assert!(help.contains(line), "missing {line:?} in:\n{help}");
    }
}
