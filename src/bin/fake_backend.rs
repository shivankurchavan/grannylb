use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    grannylb::fakebackend::run().await
}
