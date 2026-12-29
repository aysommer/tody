//! Access policy for the single shared list. Only SHA-256 digests of random keys are stored.
use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct Budget {
    start: Instant,
    used: u32,
}

impl Budget {
    fn allow(&mut self, max: u32) -> bool {
        if self.start.elapsed() >= Duration::from_secs(60) {
            self.start = Instant::now();
            self.used = 0;
        }
        if self.used >= max {
            return false;
        }
        self.used += 1;
        true
    }
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            start: Instant::now(),
            used: 0,
        }
    }
}

struct Account {
    name: String,
    role: String,
    digest: String,
    requests: Mutex<Budget>,
}

#[derive(Clone)]
pub struct Access {
    accounts: Arc<Vec<Account>>,
    invalid: Arc<Mutex<Budget>>,
    total: Arc<Mutex<Budget>>,
}

impl Access {
    pub fn parse(config: &str) -> Result<Self, &'static str> {
        let mut accounts: Vec<Account> = Vec::new();
        for line in config.lines().filter(|l| !l.trim().is_empty()) {
            let parts: Vec<_> = line.split_whitespace().collect();
            let [name, role, digest] = parts.as_slice() else {
                return Err("Invalid account record");
            };
            if !matches!(*role, "editor" | "viewer")
                || digest.len() != 64
                || !digest.bytes().all(|b| b.is_ascii_hexdigit())
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                || accounts
                    .iter()
                    .any(|a| a.name == *name || a.digest.eq_ignore_ascii_case(digest))
            {
                return Err("Invalid or duplicate account");
            }
            accounts.push(Account {
                name: name.to_string(),
                role: role.to_string(),
                digest: digest.to_ascii_lowercase(),
                requests: Mutex::default(),
            });
        }
        if accounts.is_empty() {
            return Err("No accounts configured");
        }
        Ok(Self {
            accounts: Arc::new(accounts),
            invalid: Default::default(),
            total: Default::default(),
        })
    }
}

fn limited() -> Response {
    (StatusCode::TOO_MANY_REQUESTS, [("retry-after", "60")]).into_response()
}

pub async fn authorize(State(access): State<Access>, req: Request, next: Next) -> Response {
    let key = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("");
    let digest = format!("{:x}", Sha256::digest(key.as_bytes()));
    let Some(account) = access.accounts.iter().find(|a| {
        a.digest == digest && key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())
    }) else {
        if !access.invalid.lock().unwrap().allow(30) {
            return limited();
        }
        return (StatusCode::UNAUTHORIZED, [("www-authenticate", "Bearer")]).into_response();
    };
    if !account.requests.lock().unwrap().allow(120) || !access.total.lock().unwrap().allow(600) {
        return limited();
    }
    let write = !matches!(*req.method(), Method::GET | Method::HEAD);
    if write && account.role != "editor" {
        return StatusCode::FORBIDDEN.into_response();
    }
    let method = req.method().clone();
    let mut res = next.run(req).await;
    if write {
        eprintln!(
            "account={} method={} status={}",
            account.name,
            method,
            res.status().as_u16()
        );
    }
    res.headers_mut()
        .insert("x-tody-role", HeaderValue::from_str(&account.role).unwrap());
    res
}

pub async fn headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    for (name, value) in [
        (
            "content-security-policy",
            "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        ),
        ("x-frame-options", "DENY"),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        ),
        ("cache-control", "no-store"),
    ] {
        res.headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    res
}
