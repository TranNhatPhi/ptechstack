use chrono::Utc;
use ptechstack_policy::WorkspaceRole;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::env;

const MAX_CLOCK_SKEW_SECS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeploymentMode {
    #[default]
    Development,
    Production,
}

#[derive(Debug, Clone, Default)]
pub struct AuthConfig {
    pub deployment_mode: DeploymentMode,
    pub api_token: Option<String>,
    /// Server-side role bound to `api_token` (client X-Ptechstack-Role header is NEVER trusted when api_token is used).
    pub api_token_role: Option<WorkspaceRole>,
    /// Dedicated isolated credential for remote worker nodes (`PrincipalKind::Worker` — ExecuteWorkerJob + ViewResults only).
    pub worker_token: Option<String>,
    pub oidc_issuer: Option<String>,
    pub oidc_audience: Option<String>,
    pub oidc_hmac_secret: Option<String>,
    pub github_client_id: Option<String>,
    pub github_callback_url: Option<String>,
    pub sso_role_map: HashMap<String, WorkspaceRole>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthIdentity {
    pub subject: String,
    pub email: Option<String>,
    pub auth_method: String,
    pub role: String,
    pub groups: Vec<String>,
}

impl AuthConfig {
    pub fn from_env() -> Self {
        let non_empty = |k: &str| {
            env::var(k)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        let role_map = non_empty("PTECHSTACK_SSO_ROLE_MAP")
            .map(|raw| parse_role_map(&raw))
            .unwrap_or_default();

        let env_mode = non_empty("PTECHSTACK_ENV")
            .or_else(|| non_empty("PTECHSTACK_DEPLOYMENT_MODE"))
            .map(|s| s.to_lowercase());
        let deployment_mode = match env_mode.as_deref() {
            Some("production" | "prod") => DeploymentMode::Production,
            _ => DeploymentMode::Development,
        };
        let api_token_role = non_empty("PTECHSTACK_API_TOKEN_ROLE")
            .and_then(|r| parse_role_str(&r));

        Self {
            deployment_mode,
            api_token: non_empty("PTECHSTACK_API_TOKEN"),
            api_token_role,
            worker_token: non_empty("PTECHSTACK_WORKER_TOKEN"),
            oidc_issuer: non_empty("PTECHSTACK_OIDC_ISSUER"),
            oidc_audience: non_empty("PTECHSTACK_OIDC_AUDIENCE"),
            oidc_hmac_secret: non_empty("PTECHSTACK_OIDC_HMAC_SECRET"),
            github_client_id: non_empty("GITHUB_OAUTH_CLIENT_ID"),
            github_callback_url: non_empty("GITHUB_OAUTH_CALLBACK_URL"),
            sso_role_map: role_map,
        }
    }

    /// Fail-closed auth requirement: Production mode OR any configured auth provider (including GitHub OAuth or worker token)
    /// MUST require authentication and never silently drop into local unauthenticated header mode.
    pub fn requires_auth(&self) -> bool {
        self.deployment_mode == DeploymentMode::Production
            || self.api_token.is_some()
            || self.worker_token.is_some()
            || self.oidc_hmac_secret.is_some()
            || self.github_client_id.is_some()
    }

    /// Validates that Production deployments have strict authentication & OIDC issuer/audience configured.
    pub fn validate_for_startup(&self) -> Result<(), String> {
        if self.deployment_mode == DeploymentMode::Production {
            if self.api_token.is_none() && self.oidc_hmac_secret.is_none() {
                return Err(
                    "Production startup refused: configure PTECHSTACK_API_TOKEN or PTECHSTACK_OIDC_HMAC_SECRET (local header auth is forbidden in production)."
                        .to_string(),
                );
            }
            if self.oidc_hmac_secret.is_some()
                && (self.oidc_issuer.is_none() || self.oidc_audience.is_none())
            {
                return Err(
                    "Production startup refused: PTECHSTACK_OIDC_ISSUER and PTECHSTACK_OIDC_AUDIENCE are required when OIDC JWT auth is enabled."
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    pub fn active_modes(&self) -> Vec<&'static str> {
        let mut modes = Vec::new();
        if self.api_token.is_some() {
            modes.push("bearer_token");
        }
        if self.worker_token.is_some() {
            modes.push("worker_token");
        }
        if self.oidc_hmac_secret.is_some() {
            modes.push("oidc_jwt_hs256");
        }
        if self.github_client_id.is_some() {
            modes.push("github_oauth_redirect");
        }
        if modes.is_empty() {
            modes.push("local_header");
        }
        modes
    }

    pub fn github_authorize_url(&self) -> Option<String> {
        let client_id = self.github_client_id.as_deref()?;
        let mut url = format!(
            "https://github.com/login/oauth/authorize?client_id={client_id}&scope=read:user%20read:org"
        );
        if let Some(cb) = &self.github_callback_url {
            url.push_str(&format!("&redirect_uri={cb}"));
        }
        Some(url)
    }

    /// Verifies an HS256-signed OIDC JWT and resolves the caller's WorkspaceRole via org/group mapping.
    pub fn verify_oidc_jwt(&self, token: &str) -> Result<(AuthIdentity, WorkspaceRole), String> {
        let secret = self
            .oidc_hmac_secret
            .as_deref()
            .ok_or_else(|| "OIDC HS256 secret is not configured".to_string())?;

        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err("Invalid JWT format: expected header.payload.signature".to_string());
        }

        let header_bytes = base64url_decode(parts[0])?;
        let header: Value = serde_json::from_slice(&header_bytes)
            .map_err(|e| format!("Invalid JWT header JSON: {e}"))?;
        if header.get("alg").and_then(|v| v.as_str()) != Some("HS256") {
            return Err("Unsupported JWT algorithm: only HS256 is supported".to_string());
        }

        let signing_input = format!("{}.{}", parts[0], parts[1]);
        let expected_sig = hmac_sha256(secret.as_bytes(), signing_input.as_bytes());
        let provided_sig = base64url_decode(parts[2])?;
        if !constant_time_eq(&expected_sig, &provided_sig) {
            return Err("Invalid JWT signature".to_string());
        }

        let payload_bytes = base64url_decode(parts[1])?;
        let claims: Value = serde_json::from_slice(&payload_bytes)
            .map_err(|e| format!("Invalid JWT payload JSON: {e}"))?;

        let now = Utc::now().timestamp();

        // P0/P1 Fix: `exp` claim is MANDATORY on all JWTs.
        let exp = claims
            .get("exp")
            .and_then(|v| v.as_i64())
            .ok_or_else(|| "JWT missing required 'exp' claim".to_string())?;
        if now >= exp + MAX_CLOCK_SKEW_SECS {
            return Err("JWT token has expired".to_string());
        }

        // Enforce `nbf` (Not Before) with bounded clock skew when present.
        if let Some(nbf) = claims.get("nbf").and_then(|v| v.as_i64()) {
            if now + MAX_CLOCK_SKEW_SECS < nbf {
                return Err("JWT token is not yet valid ('nbf' in the future)".to_string());
            }
        }

        // Reject future-dated `iat` claims beyond clock skew.
        if let Some(iat) = claims.get("iat").and_then(|v| v.as_i64()) {
            if iat > now + MAX_CLOCK_SKEW_SECS {
                return Err("JWT 'iat' claim is in the future".to_string());
            }
        }

        if self.deployment_mode == DeploymentMode::Production
            && (self.oidc_issuer.is_none() || self.oidc_audience.is_none())
        {
            return Err(
                "Production OIDC verification requires configured issuer and audience".to_string(),
            );
        }

        if let Some(expected_iss) = &self.oidc_issuer {
            let actual_iss = claims.get("iss").and_then(|v| v.as_str()).unwrap_or("");
            if actual_iss != expected_iss {
                return Err(format!("JWT issuer mismatch: expected '{expected_iss}'"));
            }
        }

        if let Some(expected_aud) = &self.oidc_audience {
            let aud_ok = match claims.get("aud") {
                Some(Value::String(s)) => s == expected_aud,
                Some(Value::Array(arr)) => arr
                    .iter()
                    .any(|item| item.as_str() == Some(expected_aud.as_str())),
                _ => false,
            };
            if !aud_ok {
                return Err(format!("JWT audience mismatch: expected '{expected_aud}'"));
            }
        }

        let subject = claims
            .get("sub")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "JWT missing required 'sub' claim".to_string())?
            .to_string();

        let email = claims
            .get("email")
            .and_then(|v| v.as_str())
            .map(ToString::to_string);

        let mut groups = Vec::new();
        for key in ["groups", "roles", "orgs"] {
            if let Some(arr) = claims.get(key).and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        groups.push(s.to_string());
                    }
                }
            }
        }

        let role = self.resolve_role(&groups, claims.get("role").and_then(|v| v.as_str()));
        let identity = AuthIdentity {
            subject,
            email,
            auth_method: "oidc_jwt".to_string(),
            role: role_to_str(role).to_string(),
            groups,
        };
        Ok((identity, role))
    }

    fn resolve_role(&self, groups: &[String], direct_role: Option<&str>) -> WorkspaceRole {
        let mut best: Option<WorkspaceRole> = None;

        for group in groups {
            if let Some(mapped) = self.sso_role_map.get(&group.to_lowercase()) {
                best = Some(higher_privilege(best, *mapped));
            } else if let Some(parsed) = parse_role_str(group) {
                best = Some(higher_privilege(best, parsed));
            }
        }

        if let Some(raw) = direct_role {
            if let Some(parsed) = parse_role_str(raw) {
                best = Some(higher_privilege(best, parsed));
            }
        }

        // Principle of least privilege: default to Viewer when no org group matches.
        best.unwrap_or(WorkspaceRole::Viewer)
    }
}

pub fn parse_role_str(raw: &str) -> Option<WorkspaceRole> {
    match raw.trim().to_lowercase().as_str() {
        "owner" => Some(WorkspaceRole::Owner),
        "admin" => Some(WorkspaceRole::Admin),
        "developer" => Some(WorkspaceRole::Developer),
        "reviewer" => Some(WorkspaceRole::Reviewer),
        "viewer" => Some(WorkspaceRole::Viewer),
        _ => None,
    }
}

pub fn role_to_str(role: WorkspaceRole) -> &'static str {
    match role {
        WorkspaceRole::Owner => "owner",
        WorkspaceRole::Admin => "admin",
        WorkspaceRole::Developer => "developer",
        WorkspaceRole::Reviewer => "reviewer",
        WorkspaceRole::Viewer => "viewer",
    }
}

pub fn parse_role_map(raw: &str) -> HashMap<String, WorkspaceRole> {
    let mut map = HashMap::new();
    for pair in raw.split(',') {
        if let Some((group, role_name)) = pair.split_once('=') {
            if let Some(role) = parse_role_str(role_name) {
                let key = group.trim().to_lowercase();
                if !key.is_empty() {
                    map.insert(key, role);
                }
            }
        }
    }
    map
}

fn privilege_rank(role: WorkspaceRole) -> u8 {
    match role {
        WorkspaceRole::Owner => 5,
        WorkspaceRole::Admin => 4,
        WorkspaceRole::Reviewer => 3,
        WorkspaceRole::Developer => 2,
        WorkspaceRole::Viewer => 1,
    }
}

fn higher_privilege(current: Option<WorkspaceRole>, candidate: WorkspaceRole) -> WorkspaceRole {
    match current {
        Some(existing) if privilege_rank(existing) >= privilege_rank(candidate) => existing,
        _ => candidate,
    }
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut normalized_key = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        normalized_key[..32].copy_from_slice(&hashed);
    } else {
        normalized_key[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= normalized_key[i];
        opad[i] ^= normalized_key[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let outer_hash = outer.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(&outer_hash);
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn base64url_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        }
    }
    out
}

pub fn base64url_decode(input: &str) -> Result<Vec<u8>, String> {
    let trimmed = input.trim_end_matches('=');
    let mut vals = Vec::with_capacity(trimmed.len());
    for b in trimmed.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return Err(format!("Invalid base64url byte: {b}")),
        };
        vals.push(v);
    }

    if vals.len() % 4 == 1 {
        return Err("Invalid base64url length".to_string());
    }

    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    for chunk in vals.chunks(4) {
        let a = chunk[0] as u32;
        let b = chunk[1] as u32;
        out.push(((a << 2) | (b >> 4)) as u8);
        if chunk.len() > 2 {
            let c = chunk[2] as u32;
            out.push((((b & 0x0f) << 4) | (c >> 2)) as u8);
            if chunk.len() > 3 {
                let d = chunk[3] as u32;
                out.push((((c & 0x03) << 6) | d) as u8);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
pub fn sign_test_hs256_jwt(payload: &Value, secret: &str) -> String {
    let header_b64 = base64url_encode(br#"{"alg":"HS256","typ":"JWT"}"#);
    let payload_b64 = base64url_encode(payload.to_string().as_bytes());
    let signing_input = format!("{header_b64}.{payload_b64}");
    let sig = hmac_sha256(secret.as_bytes(), signing_input.as_bytes());
    let sig_b64 = base64url_encode(&sig);
    format!("{signing_input}.{sig_b64}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn verifies_valid_oidc_jwt_and_maps_org_groups_to_rbac_role() {
        let secret = "super-secret-signing-key";
        let cfg = AuthConfig {
            oidc_issuer: Some("https://token.actions.githubusercontent.com".to_string()),
            oidc_audience: Some("ptechstack-api".to_string()),
            oidc_hmac_secret: Some(secret.to_string()),
            sso_role_map: parse_role_map("security-reviewers=reviewer,org-admins=admin"),
            ..Default::default()
        };

        let exp = Utc::now().timestamp() + 3600;
        let token = sign_test_hs256_jwt(
            &json!({
                "sub": "github|12345",
                "email": "alice@example.com",
                "iss": "https://token.actions.githubusercontent.com",
                "aud": "ptechstack-api",
                "exp": exp,
                "groups": ["security-reviewers"]
            }),
            secret,
        );

        let (identity, role) = cfg.verify_oidc_jwt(&token).unwrap();
        assert_eq!(identity.subject, "github|12345");
        assert_eq!(role, WorkspaceRole::Reviewer);
        assert_eq!(identity.role, "reviewer");
    }

    #[test]
    fn rejects_tampered_or_expired_jwt() {
        let secret = "test-secret";
        let cfg = AuthConfig {
            oidc_hmac_secret: Some(secret.to_string()),
            ..Default::default()
        };

        let expired = sign_test_hs256_jwt(
            &json!({ "sub": "bob", "exp": Utc::now().timestamp() - 120 }),
            secret,
        );
        assert!(cfg.verify_oidc_jwt(&expired).is_err());

        // P0/P1 Regression: JWT missing `exp` MUST be rejected
        let missing_exp = sign_test_hs256_jwt(&json!({ "sub": "bob" }), secret);
        assert!(cfg
            .verify_oidc_jwt(&missing_exp)
            .unwrap_err()
            .contains("exp"));

        // Future `nbf` MUST be rejected
        let future_nbf = sign_test_hs256_jwt(
            &json!({
                "sub": "bob",
                "nbf": Utc::now().timestamp() + 300,
                "exp": Utc::now().timestamp() + 600
            }),
            secret,
        );
        assert!(cfg
            .verify_oidc_jwt(&future_nbf)
            .unwrap_err()
            .contains("nbf"));

        let wrong_secret = sign_test_hs256_jwt(
            &json!({ "sub": "bob", "exp": Utc::now().timestamp() + 300 }),
            "different-secret",
        );
        assert!(cfg.verify_oidc_jwt(&wrong_secret).is_err());
    }

    #[test]
    fn enforces_fail_closed_auth_for_github_oauth_and_production_mode() {
        // P0 Regression: configuring GitHub OAuth alone MUST require auth
        let gh_only = AuthConfig {
            github_client_id: Some("gh-client-123".to_string()),
            ..Default::default()
        };
        assert!(gh_only.requires_auth());

        // Production mode without auth providers must fail startup validation
        let prod_no_auth = AuthConfig {
            deployment_mode: DeploymentMode::Production,
            ..Default::default()
        };
        assert!(prod_no_auth.requires_auth());
        assert!(prod_no_auth.validate_for_startup().is_err());

        // Production mode with OIDC secret but missing issuer/audience must fail startup validation
        let prod_incomplete_oidc = AuthConfig {
            deployment_mode: DeploymentMode::Production,
            oidc_hmac_secret: Some("secret".to_string()),
            ..Default::default()
        };
        assert!(prod_incomplete_oidc.validate_for_startup().is_err());
    }
}
