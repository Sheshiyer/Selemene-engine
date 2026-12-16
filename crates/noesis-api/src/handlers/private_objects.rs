//! Service-authenticated private objects in the same PostgreSQL database as readings.
//!
//! Field releases, Daily sessions, and Witness report bytes live here after the
//! R2 copy. Callers must present `NOESIS_OBJECT_STORE_TOKEN`. User sessions and
//! API keys are not accepted.

use crate::{
    handlers::shared_identity::{db, fail, private, HandlerError},
    AppState,
};
use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};

const MAX_OBJECT_BYTES: usize = 32 * 1024 * 1024;

fn authorized(headers: &HeaderMap) -> Result<(), HandlerError> {
    let expected = std::env::var("NOESIS_OBJECT_STORE_TOKEN").unwrap_or_default();
    let provided = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("");
    if expected.len() < 32
        || expected.len() > 200
        || provided.len() != expected.len()
        || !constant_time_eq(provided.as_bytes(), expected.as_bytes())
    {
        return Err(fail(StatusCode::UNAUTHORIZED, "OBJECT_STORE_UNAUTHORIZED"));
    }
    Ok(())
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn valid_store(store: &str) -> bool {
    matches!(store, "sessions" | "fields" | "witness")
}

fn valid_key(store: &str, key: &str) -> bool {
    if key.is_empty() || key.len() > 512 || key.contains("..") || key.starts_with('/') {
        return false;
    }
    match store {
        "sessions" => key.starts_with("sessions/v1/") || key.starts_with("pkce/v1/"),
        "fields" => key.starts_with("fields/objects/") || key.starts_with("fields/releases/"),
        "witness" => {
            key == "shesh/index.json"
                || key.starts_with("shesh/")
                || key.starts_with("witness-v2/")
        }
        _ => false,
    }
}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn etag_for(bytes: &[u8]) -> String {
    format!("\"{}\"", sha_hex(bytes))
}

pub async fn get_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((store, key)): Path<(String, String)>,
) -> Result<Response, HandlerError> {
    authorized(&headers)?;
    if !valid_store(&store) || !valid_key(&store, &key) {
        return Err(fail(StatusCode::NOT_FOUND, "OBJECT_NOT_FOUND"));
    }
    let row: Option<(Vec<u8>, String)> = sqlx::query_as(
        "SELECT bytes, etag FROM private_objects WHERE store=$1 AND object_key=$2",
    )
    .bind(&store)
    .bind(&key)
    .fetch_optional(db(&state)?)
    .await
    .map_err(|_| fail(StatusCode::SERVICE_UNAVAILABLE, "OBJECT_STORE_UNAVAILABLE"))?;
    let Some((bytes, etag)) = row else {
        return Err(fail(StatusCode::NOT_FOUND, "OBJECT_NOT_FOUND"));
    };
    let mut response = private(bytes.into_response());
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    if let Ok(value) = HeaderValue::from_str(&etag) {
        response.headers_mut().insert(header::ETAG, value);
    }
    Ok(response)
}

pub async fn put_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((store, key)): Path<(String, String)>,
    body: Bytes,
) -> Result<Response, HandlerError> {
    authorized(&headers)?;
    if !valid_store(&store) || !valid_key(&store, &key) {
        return Err(fail(StatusCode::NOT_FOUND, "OBJECT_NOT_FOUND"));
    }
    if body.is_empty() || body.len() > MAX_OBJECT_BYTES {
        return Err(fail(StatusCode::PAYLOAD_TOO_LARGE, "OBJECT_TOO_LARGE"));
    }
    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok());
    let if_match = headers
        .get(header::IF_MATCH)
        .and_then(|value| value.to_str().ok());
    if if_none_match != Some("*") && if_match.is_none() {
        return Err(fail(StatusCode::PRECONDITION_REQUIRED, "OBJECT_CONDITION_REQUIRED"));
    }
    let etag = etag_for(&body);
    let sha = sha_hex(&body);
    let pool = db(&state)?;
    let written = if if_none_match == Some("*") {
        sqlx::query(
            "INSERT INTO private_objects(store, object_key, bytes, sha256, etag)
             VALUES ($1,$2,$3,$4,$5)
             ON CONFLICT (store, object_key) DO NOTHING",
        )
        .bind(&store)
        .bind(&key)
        .bind(body.as_ref())
        .bind(&sha)
        .bind(&etag)
        .execute(pool)
        .await
    } else {
        sqlx::query(
            "UPDATE private_objects
             SET bytes=$3, sha256=$4, etag=$5, updated_at=now()
             WHERE store=$1 AND object_key=$2 AND etag=$6",
        )
        .bind(&store)
        .bind(&key)
        .bind(body.as_ref())
        .bind(&sha)
        .bind(&etag)
        .bind(if_match.unwrap_or(""))
        .execute(pool)
        .await
    }
    .map_err(|_| fail(StatusCode::SERVICE_UNAVAILABLE, "OBJECT_STORE_UNAVAILABLE"))?;
    if written.rows_affected() != 1 {
        return Err(fail(StatusCode::PRECONDITION_FAILED, "OBJECT_CONDITION_FAILED"));
    }
    let mut response = private(StatusCode::NO_CONTENT.into_response());
    if let Ok(value) = HeaderValue::from_str(&etag) {
        response.headers_mut().insert(header::ETAG, value);
    }
    Ok(response)
}

pub async fn delete_object(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((store, key)): Path<(String, String)>,
) -> Result<Response, HandlerError> {
    authorized(&headers)?;
    if store != "sessions" || !valid_key(&store, &key) {
        return Err(fail(StatusCode::NOT_FOUND, "OBJECT_NOT_FOUND"));
    }
    sqlx::query("DELETE FROM private_objects WHERE store=$1 AND object_key=$2")
        .bind(&store)
        .bind(&key)
        .execute(db(&state)?)
        .await
        .map_err(|_| fail(StatusCode::SERVICE_UNAVAILABLE, "OBJECT_STORE_UNAVAILABLE"))?;
    Ok(private(StatusCode::NO_CONTENT.into_response()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_keys_stay_inside_the_private_namespaces() {
        assert!(valid_key("witness", "shesh/index.json"));
        assert!(valid_key("fields", "fields/releases/ab.json"));
        assert!(valid_key("sessions", "sessions/v1/abc"));
        assert!(!valid_key("witness", "../secret"));
        assert!(!valid_key("fields", "witness-v2/report.json"));
        assert!(!valid_store("readings"));
    }
}
