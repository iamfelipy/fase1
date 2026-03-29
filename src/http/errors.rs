use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

// AppError é o tipo de erro central da aplicação.
// Qualquer handler pode retornar Result<T, AppError>.
// O trait IntoResponse converte o erro em uma resposta HTTP automaticamente.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("não encontrado")]
    NotFound,

    #[error("não autorizado")]
    Unauthorized,

    // anyhow::Error captura erros genéricos (IO, parse, etc.)
    #[error("erro interno")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND.into_response(),
            Self::Unauthorized => StatusCode::UNAUTHORIZED.into_response(),
            Self::Internal(e) => {
                tracing::error!("erro interno: {:?}", e);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}
