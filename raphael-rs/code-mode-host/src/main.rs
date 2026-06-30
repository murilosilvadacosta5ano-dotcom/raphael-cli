#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    raphael_code_mode_host::run_stdio().await
}
