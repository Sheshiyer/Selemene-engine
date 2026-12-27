//! Clerk session verification for shared browser entrypoints.
//!
//! Enabled only when `NOESIS_IDENTITY_PROVIDER=clerk`. The session JWT is
//! checked against the Clerk Frontend API JWKS. The verified email comes from
//! the Clerk Backend API, because the default session token does not carry it.

use crate::cf_access::CfIdentity;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct ClerkConfig {
    pub frontend_api: String,
    secret: String,
    authorized_parties: Vec<String>,
}

impl ClerkConfig {
    pub fn from_env() -> Option<Self> {
        if std::env::var("NOESIS_IDENTITY_PROVIDER").ok().as_deref() != Some("clerk") {
            return None;
        }
        let frontend_api = normalize_frontend_api(&std::env::var("CLERK_FRONTEND_API").ok()?)?;
        let secret = std::env::var("CLERK_SECRET_KEY").ok()?;
        if !secret.starts_with("sk_") || secret.len() < 16 || secret.len() > 200 {
            return None;
        }
        let authorized_parties = std::env::var("CLERK_AUTHORIZED_PARTIES")
            .ok()?
            .split(',')
            .map(str::trim)
            .filter(|party| party.starts_with("https://") && !party.contains([' ', '?', '#']))
            .map(str::to_string)
            .collect::<Vec<_>>();
        if authorized_parties.is_empty() {
            return None;
        }
        Some(Self {
            frontend_api,
            secret,
            authorized_parties,
        })
    }

    pub fn issuer(&self) -> String {
        format!("https://{}", self.frontend_api)
    }
}

pub fn clerk_mode() -> bool {
    std::env::var("NOESIS_IDENTITY_PROVIDER").ok().as_deref() == Some("clerk")
}

fn normalize_frontend_api(value: &str) -> Option<String> {
    let host = value
        .trim()
        .trim_start_matches("https://")
        .trim_end_matches('/');
    if host.is_empty()
        || host.len() > 253
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || !host.contains('.')
    {
        return None;
    }
    Some(host.to_string())
}

#[derive(Debug, Deserialize)]
struct ClerkClaims {
    iss: String,
    sub: String,
    azp: Option<String>,
    exp: usize,
}

#[derive(Debug, Clone, Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    n: String,
    e: String,
}

#[derive(Debug, Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Clone)]
struct CachedJwks {
    keys: HashMap<String, Jwk>,
    fetched_at: Instant,
}

#[derive(Debug, Deserialize)]
struct ClerkEmail {
    id: String,
    email_address: String,
    verification: Option<ClerkVerification>,
}

#[derive(Debug, Deserialize)]
struct ClerkVerification {
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ClerkUser {
    primary_email_address_id: Option<String>,
    email_addresses: Vec<ClerkEmail>,
    banned: Option<bool>,
    locked: Option<bool>,
}

pub struct ClerkValidator {
    config: ClerkConfig,
    client: Client,
    jwks: Arc<RwLock<Option<CachedJwks>>>,
}

impl ClerkValidator {
    pub fn new(config: ClerkConfig) -> Self {
        Self {
            config,
            client: Client::new(),
            jwks: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn validate_session(&self, token: &str) -> Result<CfIdentity, String> {
        let header = decode_header(token).map_err(|_| "Clerk token header is invalid".to_string())?;
        if header.alg != Algorithm::RS256 {
            return Err("Clerk token algorithm is not accepted".into());
        }
        let kid = header
            .kid
            .ok_or_else(|| "Clerk token is missing a key id".to_string())?;
        let key = self.key(&kid).await?;
        let decoding_key = DecodingKey::from_rsa_components(&key.n, &key.e)
            .map_err(|_| "Clerk signing key is invalid".to_string())?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[self.config.issuer()]);
        validation.validate_aud = false;
        validation.leeway = 30;
        let claims = decode::<ClerkClaims>(token, &decoding_key, &validation)
            .map_err(|_| "Clerk session token was rejected".to_string())?
            .claims;
        if claims.iss != self.config.issuer() || claims.exp == 0 || claims.sub.is_empty() {
            return Err("Clerk session claims are incomplete".into());
        }
        let azp = claims
            .azp
            .as_deref()
            .ok_or_else(|| "Clerk session is missing an authorized party".to_string())?;
        if !self
            .config
            .authorized_parties
            .iter()
            .any(|party| party == azp)
        {
            return Err("Clerk session authorized party is not allowed".into());
        }
        let email = self.verified_email(&claims.sub).await?;
        Ok(CfIdentity {
            issuer: self.config.issuer(),
            sub: claims.sub,
            email,
            groups: Vec::new(),
        })
    }

    async fn verified_email(&self, user_id: &str) -> Result<String, String> {
        if !user_id.starts_with("user_") || user_id.len() > 80 {
            return Err("Clerk user id is invalid".into());
        }
        let response = self
            .client
            .get(format!("https://api.clerk.com/v1/users/{user_id}"))
            .bearer_auth(&self.config.secret)
            .send()
            .await
            .map_err(|_| "Clerk user lookup failed".to_string())?;
        if !response.status().is_success() {
            return Err("Clerk user lookup was rejected".into());
        }
        let user: ClerkUser = response
            .json()
            .await
            .map_err(|_| "Clerk user response is invalid".to_string())?;
        if user.banned == Some(true) || user.locked == Some(true) {
            return Err("Clerk user is not active".into());
        }
        let primary = user
            .primary_email_address_id
            .ok_or_else(|| "Clerk user has no primary email".to_string())?;
        let email = user
            .email_addresses
            .into_iter()
            .find(|item| item.id == primary)
            .ok_or_else(|| "Clerk primary email is missing".to_string())?;
        if email.verification.and_then(|value| value.status).as_deref() != Some("verified") {
            return Err("Clerk primary email is not verified".into());
        }
        let normalized = email.email_address.trim().to_ascii_lowercase();
        if normalized.is_empty() || !normalized.contains('@') || normalized.len() > 320 {
            return Err("Clerk primary email is invalid".into());
        }
        Ok(normalized)
    }

    async fn key(&self, kid: &str) -> Result<Jwk, String> {
        {
            let cached = self.jwks.read().await;
            if let Some(keys) = cached.as_ref() {
                if keys.fetched_at.elapsed() < Duration::from_secs(3600) {
                    if let Some(key) = keys.keys.get(kid) {
                        return Ok(key.clone());
                    }
                }
            }
        }
        self.refresh().await?;
        let cached = self.jwks.read().await;
        cached
            .as_ref()
            .and_then(|keys| keys.keys.get(kid).cloned())
            .ok_or_else(|| "Clerk signing key was not found".to_string())
    }

    async fn refresh(&self) -> Result<(), String> {
        let url = format!(
            "https://{}/.well-known/jwks.json",
            self.config.frontend_api
        );
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| "Clerk JWKS request failed".to_string())?;
        if !response.status().is_success() {
            return Err("Clerk JWKS request was rejected".into());
        }
        let jwks: Jwks = response
            .json()
            .await
            .map_err(|_| "Clerk JWKS response is invalid".to_string())?;
        let keys = jwks
            .keys
            .into_iter()
            .filter(|key| key.kty.eq_ignore_ascii_case("RSA") && !key.kid.is_empty())
            .map(|key| (key.kid.clone(), key))
            .collect::<HashMap<_, _>>();
        if keys.is_empty() {
            return Err("Clerk JWKS contained no RSA keys".into());
        }
        *self.jwks.write().await = Some(CachedJwks {
            keys,
            fetched_at: Instant::now(),
        });
        Ok(())
    }
}

static VALIDATOR: std::sync::OnceLock<Option<ClerkValidator>> = std::sync::OnceLock::new();

pub fn validator() -> Option<&'static ClerkValidator> {
    VALIDATOR
        .get_or_init(|| ClerkConfig::from_env().map(ClerkValidator::new))
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontend_api_accepts_a_clerk_host_and_rejects_a_url_with_a_path() {
        assert_eq!(
            normalize_frontend_api("https://clerk.example.test/").as_deref(),
            Some("clerk.example.test")
        );
        assert!(normalize_frontend_api("https://clerk.example.test/npm").is_none());
        assert!(normalize_frontend_api("clerk").is_none());
    }
}
