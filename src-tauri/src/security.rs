use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::{api::routes::ApiState, config::SecurityConfig};

#[allow(dead_code)]
pub fn mask_secret(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }

    "******".to_string()
}

pub async fn require_token(
    State(state): State<ApiState>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if token_is_valid(
        &state.security,
        request.headers().get(header::AUTHORIZATION),
    ) {
        return Ok(next.run(request).await);
    }

    Err(StatusCode::UNAUTHORIZED)
}

fn token_is_valid(security: &SecurityConfig, authorization: Option<&header::HeaderValue>) -> bool {
    if security.token.is_empty() {
        return true;
    }

    let Some(authorization) = authorization.and_then(|value| value.to_str().ok()) else {
        return false;
    };

    authorization == format!("Bearer {}", security.token)
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn empty_token_allows_local_requests() {
        let security = SecurityConfig {
            token: String::new(),
            allow_origins: vec![],
            allow_lan: false,
        };

        assert!(token_is_valid(&security, None));
    }

    #[test]
    fn configured_token_requires_bearer_header() {
        let security = SecurityConfig {
            token: "secret".to_string(),
            allow_origins: vec![],
            allow_lan: false,
        };

        assert!(token_is_valid(
            &security,
            Some(&HeaderValue::from_static("Bearer secret"))
        ));
        assert!(!token_is_valid(
            &security,
            Some(&HeaderValue::from_static("Bearer wrong"))
        ));
        assert!(!token_is_valid(&security, None));
    }
}
