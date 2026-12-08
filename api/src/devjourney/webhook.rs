//! Authenticated GitHub push webhooks that drop DevJourney's cached contents.
//!
//! GitHub signs the raw request body, so the signature is checked against the bytes received,
//! before any JSON decoding. Every response is `no-store`; none of them echo the payload, the
//! secret or the signature.

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::sync::Arc;

use super::DevJourney;

/// Bound unauthenticated request buffering. Oversized pushes fall back to normal cache expiry.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

const MIN_SECRET_BYTES: usize = 32;
const SIGNATURE_PREFIX: &str = "sha256=";
const DIGEST_HEX_BYTES: usize = 64;

pub(super) struct Config {
    secret: Vec<u8>,
}

impl Config {
    pub(super) fn new(secret: String) -> Result<Self, &'static str> {
        if secret.len() < MIN_SECRET_BYTES {
            return Err("webhook secret must be at least 32 bytes");
        }
        Ok(Self {
            secret: secret.into_bytes(),
        })
    }
}

/// Only the push envelope's branch and repository identity are needed; every other GitHub field
/// is ignored so a schema addition upstream cannot break invalidation.
#[derive(Deserialize)]
struct Hook {
    #[serde(rename = "ref")]
    reference: Option<String>,
    deleted: Option<bool>,
    repository: Option<Repository>,
}

#[derive(Deserialize)]
struct Repository {
    full_name: Option<String>,
    default_branch: Option<String>,
}

struct AuthenticatedBody<'a>(&'a [u8]);

impl<'a> AuthenticatedBody<'a> {
    fn verify(proxy: &DevJourney, headers: &HeaderMap, body: &'a [u8]) -> Result<Self, StatusCode> {
        if body.len() > MAX_BODY_BYTES {
            return Err(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let config = proxy
            .webhook
            .as_ref()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let signature = headers
            .get("x-hub-signature-256")
            .and_then(|value| value.to_str().ok())
            .ok_or(StatusCode::UNAUTHORIZED)?;
        if !signature_matches(&config.secret, signature, body) {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Self(body))
    }

    fn parse(self) -> Result<Hook, serde_json::Error> {
        // Only authenticated, bounded bytes reach the fixed envelope schema.
        let mut decoder = serde_json::Deserializer::from_slice(self.0);
        let hook = Hook::deserialize(&mut decoder)?;
        decoder.end()?;
        Ok(hook)
    }
}

pub async fn receive(
    State(proxy): State<Arc<DevJourney>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let authenticated = match AuthenticatedBody::verify(&proxy, &headers, &body) {
        Ok(authenticated) => authenticated,
        Err(status) => return respond(status),
    };
    let Ok(hook) = authenticated.parse() else {
        return respond(StatusCode::BAD_REQUEST);
    };
    let Some(full_name) = hook
        .repository
        .as_ref()
        .and_then(|repository| repository.full_name.as_deref())
        .filter(|full_name| !full_name.is_empty())
    else {
        return respond(StatusCode::FORBIDDEN);
    };
    if !full_name.eq_ignore_ascii_case(&proxy.repository) {
        return respond(StatusCode::FORBIDDEN);
    }
    let event = headers
        .get("x-github-event")
        .and_then(|value| value.to_str().ok());
    match event {
        Some("ping") => respond(StatusCode::NO_CONTENT),
        Some("push") => push(&proxy, &hook, &body).await,
        _ => respond(StatusCode::ACCEPTED),
    }
}

async fn push(proxy: &DevJourney, hook: &Hook, body: &[u8]) -> Response {
    let Some(default_branch) = hook
        .repository
        .as_ref()
        .and_then(|repository| repository.default_branch.as_deref())
        .filter(|branch| !branch.is_empty())
    else {
        return respond(StatusCode::BAD_REQUEST);
    };
    let Some(reference) = hook
        .reference
        .as_deref()
        .filter(|reference| !reference.is_empty())
    else {
        return respond(StatusCode::BAD_REQUEST);
    };
    // Deletions and pushes to other branches keep the cache: the default branch did not change.
    if hook.deleted.unwrap_or(false)
        || reference.strip_prefix("refs/heads/") != Some(default_branch)
    {
        return respond(StatusCode::ACCEPTED);
    }
    match proxy.invalidate(&delivery_id(body)).await {
        Ok(_) => respond(StatusCode::NO_CONTENT),
        Err(_) => {
            let mut response = respond(StatusCode::SERVICE_UNAVAILABLE);
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from_static("1"));
            response
        }
    }
}

/// Hash the authenticated body so unsigned delivery headers cannot defeat deduplication.
fn delivery_id(body: &[u8]) -> String {
    hex::encode(Sha256::digest(body))
}

fn signature_matches(secret: &[u8], signature: &str, body: &[u8]) -> bool {
    let Some(digest) = signature.strip_prefix(SIGNATURE_PREFIX) else {
        return false;
    };
    let mut expected = [0; 32];
    if digest.len() != DIGEST_HEX_BYTES || hex::decode_to_slice(digest, &mut expected).is_err() {
        return false;
    }
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
        return false;
    };
    mac.update(body);
    // Constant-time comparison: a signature probe must not learn the expected digest by timing.
    mac.verify_slice(&expected).is_ok()
}

fn respond(status: StatusCode) -> Response {
    let mut response = status.into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
mod tests;
