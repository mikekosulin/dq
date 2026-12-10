#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dq_cli::cli::run().await
}
