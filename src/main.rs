use fase1::{Config, serve};

#[tokio::main]
async fn main() {
    // Inicializa logs no terminal: RUST_LOG=debug cargo run
    tracing_subscriber::fmt::init();

    let config = Config::try_build().expect("falhou ao ler configuração");
    serve(config).await.expect("falhou ao iniciar servidor");
}
