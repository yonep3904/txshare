use anyhow::Result;

use crate::config::{self, Config};

pub fn run(repo: Option<String>) -> Result<()> {
    match repo {
        Some(url) => {
            let mut config = Config::load()?;
            config.repository.url = url.clone();
            config.save()?;
            eprintln!("リポジトリのURLを変更しました: {}", url);
        }
        None => {
            let config = Config::load()?;
            println!("設定ファイル: {}", config::config_path()?.display());
            println!("ローカルリポジトリ: {}", config::repo_dir()?.display());
            println!();
            println!("[repository]");
            println!("url = \"{}\"", config.repository.url);
        }
    }
    Ok(())
}
