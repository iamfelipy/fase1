use axum::Json;
use serde::Serialize;

// env!("CARGO_PKG_VERSION") lê a versão do Cargo.toml em tempo de compilação.
#[derive(Serialize)]
pub struct HealthResponse {
    version: &'static str,
    status: &'static str,
}

// Handler mais simples possível: não recebe nada, retorna JSON.
// Axum infere automaticamente que é GET e que retorna 200 OK.
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        version: env!("CARGO_PKG_VERSION"),
        status: "ok",
    })
}
