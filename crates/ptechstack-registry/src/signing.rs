use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const SIGNATURE_FILENAME: &str = "ptechstack-pack.sig.json";
pub const ALG_ED25519: &str = "ed25519+merkle-sha256";
pub const ALG_HMAC: &str = "hmac-sha256+merkle-sha256";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublisherKeypair {
    pub algorithm: String,
    pub key_id: String,
    pub public_key_hex: String,
    pub private_key_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackSignature {
    pub schema_version: String,
    pub algorithm: String,
    pub key_id: String,
    #[serde(default)]
    pub public_key: Option<String>,
    pub signed_at: DateTime<Utc>,
    pub root_sha256: String,
    pub files: BTreeMap<String, String>,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackVerificationReport {
    pub valid: bool,
    pub signature_present: bool,
    pub signature_checked: bool,
    pub algorithm: String,
    pub key_id: String,
    pub root_sha256: String,
    pub verified_files: usize,
    pub errors: Vec<String>,
}

/// Generates a fresh Ed25519 asymmetric keypair for public Marketplace pack publishers.
pub fn generate_ed25519_keypair(key_id: Option<&str>) -> io::Result<PublisherKeypair> {
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed)
        .map_err(|e| io::Error::other(format!("OS CSPRNG error: {e}")))?;
    let signing_key = SigningKey::from_bytes(&seed);
    let pub_bytes = signing_key.verifying_key().to_bytes();
    let pub_hex = hex_encode(&pub_bytes);
    let priv_hex = hex_encode(&seed);
    let resolved_kid = key_id
        .filter(|s| !s.trim().is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("ed25519:{}", &pub_hex[..16]));
    Ok(PublisherKeypair {
        algorithm: "ed25519".to_string(),
        key_id: resolved_kid,
        public_key_hex: pub_hex,
        private_key_hex: priv_hex,
    })
}

pub fn compute_pack_manifest_hashes(
    pack_dir: &Path,
) -> io::Result<(BTreeMap<String, String>, String)> {
    let mut files = BTreeMap::new();

    for entry in WalkDir::new(pack_dir)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            name != ".git" && name != "node_modules" && name != "target"
        })
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let rel = entry
            .path()
            .strip_prefix(pack_dir)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let rel_norm = rel.to_string_lossy().replace('\\', "/");
        if rel_norm == SIGNATURE_FILENAME {
            continue;
        }
        let bytes = fs::read(entry.path())?;
        files.insert(rel_norm, sha256_hex(&bytes));
    }

    let mut root_hasher = Sha256::new();
    for (rel, digest) in &files {
        root_hasher.update(rel.as_bytes());
        root_hasher.update(b":");
        root_hasher.update(digest.as_bytes());
        root_hasher.update(b"\n");
    }
    let root_sha256 = hex_encode(&root_hasher.finalize());
    Ok((files, root_sha256))
}

/// Signs a pack directory with an Ed25519 asymmetric publisher private key (64-char hex).
pub fn sign_pack_dir_ed25519(
    pack_dir: &Path,
    private_key_hex: &str,
    key_id: Option<&str>,
) -> io::Result<PackSignature> {
    let seed = decode_fixed_hex::<32>(private_key_hex, "Ed25519 private key")?;
    let signing_key = SigningKey::from_bytes(&seed);
    let pub_hex = hex_encode(&signing_key.verifying_key().to_bytes());
    let resolved_kid = key_id
        .filter(|s| !s.trim().is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("ed25519:{}", &pub_hex[..16]));

    let (files, root_sha256) = compute_pack_manifest_hashes(pack_dir)?;
    let signed_at = Utc::now();
    let canonical = canonical_signing_payload("1.0", &resolved_kid, &root_sha256, &signed_at);
    let sig = signing_key.sign(canonical.as_bytes());

    Ok(PackSignature {
        schema_version: "1.0".to_string(),
        algorithm: ALG_ED25519.to_string(),
        key_id: resolved_kid,
        public_key: Some(pub_hex),
        signed_at,
        root_sha256,
        files,
        signature: Some(hex_encode(&sig.to_bytes())),
    })
}

/// Signs a pack directory using symmetric HMAC-SHA256 (or unsigned Merkle checksums when key is None).
pub fn sign_pack_dir(
    pack_dir: &Path,
    signing_key: Option<&str>,
    key_id: Option<&str>,
) -> io::Result<PackSignature> {
    let (files, root_sha256) = compute_pack_manifest_hashes(pack_dir)?;
    let signed_at = Utc::now();

    let (algorithm, resolved_key_id, signature) = match signing_key.filter(|k| !k.is_empty()) {
        Some(key) => {
            let kid = key_id
                .map(ToString::to_string)
                .unwrap_or_else(|| format!("sha256:{}", &sha256_hex(key.as_bytes())[..16]));
            let canonical = canonical_signing_payload("1.0", &kid, &root_sha256, &signed_at);
            let mac = hmac_sha256(key.as_bytes(), canonical.as_bytes());
            (ALG_HMAC.to_string(), kid, Some(hex_encode(&mac)))
        }
        None => (
            "merkle-sha256-attestation".to_string(),
            key_id.unwrap_or("unsigned-checksum").to_string(),
            None,
        ),
    };

    Ok(PackSignature {
        schema_version: "1.0".to_string(),
        algorithm,
        key_id: resolved_key_id,
        public_key: None,
        signed_at,
        root_sha256,
        files,
        signature,
    })
}

pub fn write_pack_signature(pack_dir: &Path, sig: &PackSignature) -> io::Result<PathBuf> {
    let out = pack_dir.join(SIGNATURE_FILENAME);
    let body = serde_json::to_string_pretty(sig)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(&out, body)?;
    Ok(out)
}

pub fn verify_pack_dir(
    pack_dir: &Path,
    signing_key: Option<&str>,
    require_key: bool,
) -> io::Result<PackVerificationReport> {
    verify_pack_dir_with_keys(pack_dir, signing_key, None, require_key)
}

pub fn verify_pack_dir_with_keys(
    pack_dir: &Path,
    hmac_key: Option<&str>,
    ed25519_public_key_hex: Option<&str>,
    require_key: bool,
) -> io::Result<PackVerificationReport> {
    let sig_path = pack_dir.join(SIGNATURE_FILENAME);
    if !sig_path.is_file() {
        return Ok(PackVerificationReport {
            valid: false,
            signature_present: false,
            signature_checked: false,
            algorithm: String::new(),
            key_id: String::new(),
            root_sha256: String::new(),
            verified_files: 0,
            errors: vec![format!(
                "Missing signature file '{}'. Sign pack first with `ptechstack sign --pack <dir>`.",
                SIGNATURE_FILENAME
            )],
        });
    }

    let raw = fs::read_to_string(&sig_path)?;
    let sig: PackSignature = serde_json::from_str(&raw)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let (actual_files, actual_root) = compute_pack_manifest_hashes(pack_dir)?;
    let mut errors = Vec::new();
    let mut verified_files = 0usize;

    for (path, expected_hash) in &sig.files {
        match actual_files.get(path) {
            None => errors.push(format!("Missing file from signed manifest: {path}")),
            Some(actual_hash) if actual_hash != expected_hash => {
                errors.push(format!("Tampered file detected (SHA-256 mismatch): {path}"));
            }
            Some(_) => verified_files += 1,
        }
    }

    for path in actual_files.keys() {
        if !sig.files.contains_key(path) {
            errors.push(format!("Unexpected unsigned file added to pack: {path}"));
        }
    }

    if actual_root != sig.root_sha256 {
        errors.push(format!(
            "Merkle root SHA-256 mismatch (expected {}, got {})",
            sig.root_sha256, actual_root
        ));
    }

    let mut signature_checked = false;
    if let Some(expected_sig_hex) = &sig.signature {
        let canonical = canonical_signing_payload(
            &sig.schema_version,
            &sig.key_id,
            &sig.root_sha256,
            &sig.signed_at,
        );
        if sig.algorithm == ALG_ED25519 {
            let explicit_pub = ed25519_public_key_hex.filter(|k| !k.trim().is_empty());
            if let (Some(exp), Some(emb)) = (explicit_pub, sig.public_key.as_deref()) {
                if !exp.trim().eq_ignore_ascii_case(emb.trim()) {
                    errors.push(
                        "Publisher Ed25519 public key mismatch against signed manifest public_key"
                            .to_string(),
                    );
                }
            }
            let effective_pub = if require_key {
                explicit_pub
            } else {
                explicit_pub.or(sig.public_key.as_deref())
            };

            match effective_pub {
                Some(pub_hex) => {
                    signature_checked = true;
                    match (
                        decode_fixed_hex::<32>(pub_hex, "Ed25519 public key"),
                        decode_fixed_hex::<64>(expected_sig_hex, "Ed25519 signature"),
                    ) {
                        (Ok(pub_bytes), Ok(sig_bytes)) => {
                            match VerifyingKey::from_bytes(&pub_bytes) {
                                Ok(vk) => {
                                    let signature = Signature::from_bytes(&sig_bytes);
                                    if vk.verify(canonical.as_bytes(), &signature).is_err() {
                                        errors.push(
                                            "Cryptographic Ed25519 signature verification failed"
                                                .to_string(),
                                        );
                                    }
                                }
                                Err(_) => errors.push("Invalid Ed25519 public key bytes".to_string()),
                            }
                        }
                        (Err(e), _) | (_, Err(e)) => errors.push(e.to_string()),
                    }
                }
                None => {
                    errors.push(
                        "Pack is Ed25519-signed; provide --public-key (or PTECHSTACK_ED25519_PUBLIC_KEY) to verify publisher identity."
                            .to_string(),
                    );
                }
            }
        } else {
            match hmac_key.filter(|k| !k.is_empty()) {
                Some(key) => {
                    signature_checked = true;
                    let expected_mac =
                        hex_encode(&hmac_sha256(key.as_bytes(), canonical.as_bytes()));
                    if !constant_time_eq(expected_mac.as_bytes(), expected_sig_hex.as_bytes()) {
                        errors.push(
                            "Cryptographic HMAC-SHA256 signature verification failed".to_string(),
                        );
                    }
                }
                None if require_key => {
                    errors.push(
                        "Pack is cryptographically signed; provide --key or PTECHSTACK_SIGNING_KEY to verify signature."
                            .to_string(),
                    );
                }
                None => {}
            }
        }
    } else if require_key {
        errors.push(
            "Pack only contains unsigned checksums; cryptographic signature required.".to_string(),
        );
    }

    Ok(PackVerificationReport {
        valid: errors.is_empty(),
        signature_present: true,
        signature_checked,
        algorithm: sig.algorithm,
        key_id: sig.key_id,
        root_sha256: sig.root_sha256,
        verified_files,
        errors,
    })
}

fn canonical_signing_payload(
    schema_version: &str,
    key_id: &str,
    root_sha256: &str,
    signed_at: &DateTime<Utc>,
) -> String {
    format!(
        "{schema_version}\n{key_id}\n{root_sha256}\n{}",
        signed_at.to_rfc3339()
    )
}

fn sha256_hex(data: &[u8]) -> String {
    hex_encode(&Sha256::digest(data))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn decode_fixed_hex<const N: usize>(hex_str: &str, label: &str) -> io::Result<[u8; N]> {
    let trimmed = hex_str.trim();
    if trimmed.len() != N * 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "Invalid {label}: expected {} hex characters, got {}",
                N * 2,
                trimmed.len()
            ),
        ));
    }
    let mut out = [0u8; N];
    for (i, slot) in out.iter_mut().enumerate() {
        let pair = &trimmed[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(pair, 16).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid hex character in {label}"),
            )
        })?;
    }
    Ok(out)
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        k[..32].copy_from_slice(&hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn signs_and_verifies_pack_and_detects_tampering_or_wrong_key() {
        let tmp = tempdir().unwrap();
        let skill_dir = tmp.path().join("skills").join("review");
        fs::create_dir_all(&skill_dir).unwrap();
        let skill_file = skill_dir.join("SKILL.md");
        fs::write(
            &skill_file,
            "---\nname: review\nversion: 1.0.0\ndescription: Review\n---\nBody\n",
        )
        .unwrap();

        let key = "maintainer-release-secret";
        let sig = sign_pack_dir(tmp.path(), Some(key), Some("release-key-1")).unwrap();
        write_pack_signature(tmp.path(), &sig).unwrap();

        let ok_report = verify_pack_dir(tmp.path(), Some(key), true).unwrap();
        assert!(ok_report.valid);
        assert!(ok_report.signature_checked);
        assert_eq!(ok_report.verified_files, 1);

        let bad_key = verify_pack_dir(tmp.path(), Some("wrong-key"), true).unwrap();
        assert!(!bad_key.valid);
        assert!(bad_key.errors.iter().any(|e| e.contains("HMAC-SHA256")));

        let injected = tmp.path().join("injected.sh");
        fs::write(&injected, "echo pwned").unwrap();
        let inj_report = verify_pack_dir(tmp.path(), Some(key), true).unwrap();
        assert!(!inj_report.valid);
        assert!(inj_report
            .errors
            .iter()
            .any(|e| e.contains("Unexpected unsigned file")));
        fs::remove_file(&injected).unwrap();

        fs::write(
            &skill_file,
            "---\nname: review\nversion: 1.0.0\ndescription: Tampered\n---\nBody\n",
        )
        .unwrap();
        let tamper_report = verify_pack_dir(tmp.path(), Some(key), true).unwrap();
        assert!(!tamper_report.valid);
        assert!(tamper_report
            .errors
            .iter()
            .any(|e| e.contains("Tampered file")));
    }

    #[test]
    fn generates_ed25519_keypair_signs_verifies_and_rejects_wrong_pubkey() {
        let tmp = tempdir().unwrap();
        let skill_dir = tmp.path().join("skills").join("audit");
        fs::create_dir_all(&skill_dir).unwrap();
        let skill_file = skill_dir.join("SKILL.md");
        fs::write(
            &skill_file,
            "---\nname: audit\nversion: 1.0.0\ndescription: Security audit\n---\nBody\n",
        )
        .unwrap();

        let kp1 = generate_ed25519_keypair(Some("publisher-acme")).unwrap();
        let kp2 = generate_ed25519_keypair(Some("publisher-other")).unwrap();
        assert_eq!(kp1.public_key_hex.len(), 64);
        assert_eq!(kp1.private_key_hex.len(), 64);

        let sig = sign_pack_dir_ed25519(tmp.path(), &kp1.private_key_hex, Some(&kp1.key_id)).unwrap();
        assert_eq!(sig.algorithm, ALG_ED25519);
        write_pack_signature(tmp.path(), &sig).unwrap();

        // 1. Valid with publisher's Ed25519 public key
        let ok = verify_pack_dir_with_keys(tmp.path(), None, Some(&kp1.public_key_hex), true).unwrap();
        assert!(ok.valid);
        assert!(ok.signature_checked);
        assert_eq!(ok.algorithm, ALG_ED25519);

        // 2. Wrong publisher public key is rejected
        let wrong =
            verify_pack_dir_with_keys(tmp.path(), None, Some(&kp2.public_key_hex), true).unwrap();
        assert!(!wrong.valid);
        assert!(wrong.errors.iter().any(|e| e.contains("Ed25519")));

        // 3. Missing explicit public key when require_key=true is rejected
        let missing_pk = verify_pack_dir_with_keys(tmp.path(), None, None, true).unwrap();
        assert!(!missing_pk.valid);
    }
}
