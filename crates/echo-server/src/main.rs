#[tokio::main]
async fn main() -> std::io::Result<()> {
    echo_server::run().await
}
