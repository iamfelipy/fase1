mod config;
mod http;

pub use config::Config;

use axum::Router;
use axum::routing::get;
use std::net::SocketAddr;
use tokio::net::TcpListener;

// Monta o Router com todas as rotas da aplicação.
// Retorna um Router que pode ser testado ou servido.
pub fn api() -> Router {
    Router::new()
        .route("/healthz", get(http::routes::healthz::health))
}

// Faz o bind na porta e fica ouvindo requisições.
pub async fn serve(config: Config) -> anyhow::Result<()> {
    let addr = SocketAddr::from((config.ip, config.port));
    let listener = TcpListener::bind(addr).await?;

    tracing::info!("Servidor rodando em http://{}", addr);

    axum::serve(listener, api())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

// Aguarda Ctrl+C para encerrar o servidor sem perder requisições em andamento.
async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("falhou ao instalar handler Ctrl+C");
    tracing::info!("Encerrando servidor...");
}
