use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub repository: RepositoryConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RepositoryConfig {
    pub url: String,
}

impl Config {
    pub fn new(repo_url: String) -> Self {
        Config {
            repository: RepositoryConfig { url: repo_url },
        }
    }

    pub fn load() -> Result<Self> {
        let path = config_path()?;
        let content = fs::read_to_string(&path)
            .with_context(|| format!("設定ファイルを読み込めません: {}", path.display()))?;
        let config: Config = toml::from_str(&content)
            .with_context(|| "設定ファイルのパースに失敗しました")?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("ディレクトリを作成できません: {}", parent.display()))?;
        }
        let content = toml::to_string_pretty(self)
            .with_context(|| "設定のシリアライズに失敗しました")?;
        fs::write(&path, content)
            .with_context(|| format!("設定ファイルを書き込めません: {}", path.display()))?;
        Ok(())
    }
}

pub fn config_path() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("設定ディレクトリが見つかりません"))?;
    Ok(config_dir.join("tsshare").join("config.toml"))
}

pub fn config_exists() -> bool {
    config_path().map(|p| p.exists()).unwrap_or(false)
}

pub fn repo_dir() -> Result<PathBuf> {
    let data_dir = dirs::data_local_dir()
        .ok_or_else(|| anyhow::anyhow!("データディレクトリが見つかりません"))?;
    Ok(data_dir.join("tsshare").join("repo"))
}
