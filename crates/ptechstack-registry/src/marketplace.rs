use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const EMBEDDED_MARKETPLACE_INDEX: &str = include_str!("../assets/marketplace-index.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackDeprecation {
    pub reason: String,
    #[serde(default)]
    pub replacement: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplacePack {
    pub id: String,
    #[serde(default)]
    pub alias: Option<String>,
    pub name: String,
    #[serde(default = "default_pack_version")]
    pub version: String,
    pub author: String,
    pub tier: String,
    pub category: String,
    pub source: String,
    #[serde(default)]
    pub subdir: Option<String>,
    #[serde(default)]
    pub local_example: Option<String>,
    pub description: String,
    #[serde(default)]
    pub ptechstack_compat: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub publisher_public_key: Option<String>,
    #[serde(default)]
    pub deprecated: Option<PackDeprecation>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub adapters: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub license: String,
    #[serde(default)]
    pub verified: bool,
}

fn default_pack_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketplaceIndex {
    pub schema_version: String,
    pub updated_at: String,
    #[serde(default)]
    pub description: Option<String>,
    pub packs: Vec<MarketplacePack>,
}

/// Loads the open community marketplace index using One Core priority:
/// 1. Workspace custom index `.ptechstack/marketplace.json` (team/private overrides merged on top)
/// 2. Repository `marketplace/index.json` (if present in project_root)
/// 3. Built-in embedded `marketplace/index.json` shipped inside the binary.
pub fn load_marketplace_index(project_root: &Path) -> MarketplaceIndex {
    let mut base: MarketplaceIndex = {
        let local_repo_index = project_root.join("marketplace").join("index.json");
        if local_repo_index.is_file() {
            fs::read_to_string(&local_repo_index)
                .ok()
                .and_then(|s| serde_json::from_str::<MarketplaceIndex>(&s).ok())
                .unwrap_or_else(load_embedded_marketplace_index)
        } else {
            load_embedded_marketplace_index()
        }
    };

    // Merge optional team/private community index override if present
    let custom_override = project_root.join(".ptechstack").join("marketplace.json");
    if custom_override.is_file() {
        if let Ok(raw) = fs::read_to_string(custom_override) {
            if let Ok(extra) = serde_json::from_str::<MarketplaceIndex>(&raw) {
                for pack in extra.packs {
                    if let Some(existing) = base.packs.iter_mut().find(|p| p.id == pack.id) {
                        *existing = pack;
                    } else {
                        base.packs.push(pack);
                    }
                }
            }
        }
    }

    base
}

pub fn load_embedded_marketplace_index() -> MarketplaceIndex {
    serde_json::from_str(EMBEDDED_MARKETPLACE_INDEX).unwrap_or_else(|_| MarketplaceIndex {
        schema_version: "1.0.0".to_string(),
        updated_at: "2026-12-11".to_string(),
        description: None,
        packs: Vec::new(),
    })
}

pub fn search_marketplace(index: &MarketplaceIndex, query: &str) -> Vec<MarketplacePack> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return index.packs.clone();
    }
    index
        .packs
        .iter()
        .filter(|p| {
            p.id.to_lowercase().contains(&q)
                || p.name.to_lowercase().contains(&q)
                || p.author.to_lowercase().contains(&q)
                || p.category.to_lowercase().contains(&q)
                || p.description.to_lowercase().contains(&q)
                || p.alias
                    .as_deref()
                    .is_some_and(|a| a.to_lowercase().contains(&q))
                || p.tags.iter().any(|t| t.to_lowercase().contains(&q))
                || p.skills.iter().any(|s| s.to_lowercase().contains(&q))
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn loads_embedded_open_index_and_merges_workspace_community_override() {
        let tmp = tempdir().unwrap();
        let base = load_marketplace_index(tmp.path());
        assert!(base.packs.len() >= 6);
        assert!(base.packs.iter().any(|p| p.id == "ptechstack-core"));

        let matches = search_marketplace(&base, "rust");
        assert!(matches.iter().any(|p| p.id == "ptechstack-rust-pack"));

        // Community/team override under .ptechstack/marketplace.json
        let override_dir = tmp.path().join(".ptechstack");
        fs::create_dir_all(&override_dir).unwrap();
        fs::write(
            override_dir.join("marketplace.json"),
            r#"{
              "schema_version": "1.0.0",
              "updated_at": "2026-12-11",
              "packs": [{
                "id": "acme-go-pack",
                "alias": "go",
                "name": "Acme Go Microservices Pack",
                "author": "acme-oss",
                "tier": "community",
                "category": "backend",
                "source": "github:acme-oss/ptechstack-go-pack",
                "description": "Community Go concurrency and gRPC audit skills.",
                "skills": ["go-concurrency-review"],
                "tags": ["go", "grpc"],
                "license": "MIT",
                "verified": false
              }]
            }"#,
        )
        .unwrap();

        let merged = load_marketplace_index(tmp.path());
        assert!(merged.packs.iter().any(|p| p.id == "acme-go-pack"));
        let go_hits = search_marketplace(&merged, "grpc");
        assert_eq!(go_hits.len(), 1);
        assert_eq!(go_hits[0].author, "acme-oss");
    }
}
