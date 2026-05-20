use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_ITEM_KEY: &str = "_default";
pub const DEFAULT_ITEM_FILE: &str = "_default.txt";
pub const ITEMS_DIR: &str = "items";
pub const META_FILE: &str = "meta.json";
const PREVIEW_LEN: usize = 40;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetaItem {
    pub path: String,
    pub updated_at: DateTime<Local>,
    pub size: u64,
    pub preview: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Meta {
    pub items: HashMap<String, MetaItem>,
}

impl Meta {
    pub fn new() -> Self {
        Meta {
            items: HashMap::new(),
        }
    }

    pub fn load(repo_path: &Path) -> Result<Self> {
        let meta_path = repo_path.join(META_FILE);
        if !meta_path.exists() {
            return Ok(Meta::new());
        }
        let content = fs::read_to_string(&meta_path)
            .with_context(|| format!("meta.jsonを読み込めません: {}", meta_path.display()))?;
        let meta: Meta = serde_json::from_str(&content)
            .with_context(|| "meta.jsonのパースに失敗しました")?;
        Ok(meta)
    }

    pub fn save(&self, repo_path: &Path) -> Result<()> {
        let meta_path = repo_path.join(META_FILE);
        let content = serde_json::to_string_pretty(self)
            .with_context(|| "meta.jsonのシリアライズに失敗しました")?;
        fs::write(&meta_path, content)
            .with_context(|| format!("meta.jsonを書き込めません: {}", meta_path.display()))?;
        Ok(())
    }

    pub fn upsert(&mut self, key: &str, content: &str, file_path: &str) {
        let preview = make_preview(content);
        let size = content.len() as u64;
        self.items.insert(
            key.to_string(),
            MetaItem {
                path: file_path.to_string(),
                updated_at: Local::now(),
                size,
                preview,
            },
        );
    }

    pub fn remove(&mut self, key: &str) -> bool {
        self.items.remove(key).is_some()
    }
}

pub fn item_key(name: Option<&str>) -> String {
    name.map(|n| n.to_string())
        .unwrap_or_else(|| DEFAULT_ITEM_KEY.to_string())
}

pub fn item_file_path(name: Option<&str>) -> PathBuf {
    match name {
        None => PathBuf::from(DEFAULT_ITEM_FILE),
        Some(n) => PathBuf::from(ITEMS_DIR).join(format!("{}.txt", n)),
    }
}

pub fn item_file_path_str(name: Option<&str>) -> String {
    item_file_path(name).to_string_lossy().to_string()
}

fn make_preview(content: &str) -> String {
    let one_line: String = content.lines().next().unwrap_or("").chars().take(PREVIEW_LEN).collect();
    if content.len() > PREVIEW_LEN || content.contains('\n') {
        format!("{}...", one_line)
    } else {
        one_line
    }
}

pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{}B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1}KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1}MB", bytes as f64 / (1024.0 * 1024.0))
    }
}
