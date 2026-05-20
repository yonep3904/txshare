use anyhow::{bail, Result};
use std::fs;
use std::io::{self, Read};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{item_file_path, item_file_path_str, item_key, Meta};

pub fn run(name: Option<String>, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let mut content = String::new();
    io::stdin().read_to_string(&mut content)?;

    if content.is_empty() {
        bail!("標準入力が空です");
    }

    let repo = GitRepo::new(&repo_dir, debug);

    // pull で同期
    eprintln!("リモートリポジトリと同期しています...");
    repo.pull()?;

    let name_ref = name.as_deref();
    let key = item_key(name_ref);
    let rel_path = item_file_path(name_ref);
    let abs_path = repo_dir.join(&rel_path);

    // items/ ディレクトリを作成
    if let Some(parent) = abs_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(&abs_path, &content)?;

    let mut meta = Meta::load(&repo_dir)?;
    meta.upsert(&key, &content, &item_file_path_str(name_ref));
    meta.save(&repo_dir)?;

    repo.add_all()?;
    let commit_msg = if name_ref.is_some() {
        format!("put: update {}", key)
    } else {
        "put: update default".to_string()
    };
    repo.commit(&commit_msg)?;

    eprintln!("リモートリポジトリにプッシュしています...");
    repo.push()?;

    if let Some(n) = &name {
        eprintln!("テキスト '{}' を共有しました。", n);
    } else {
        eprintln!("無名テキストを共有しました。");
    }

    Ok(())
}
