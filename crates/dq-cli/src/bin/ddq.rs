#[tokio::main]
async fn main() -> anyhow::Result<std::process::ExitCode> {
    dq_cli::cli::run().await
}
