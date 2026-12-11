#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() -> std::io::Result<()> {
    echo_server::run().await
}

#[cfg(target_arch = "wasm32")]
fn main() {}
