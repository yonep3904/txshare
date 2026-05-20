use anyhow::{bail, Result};
use std::fs;
use std::io::{self, Read};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{item_file_path, item_file_path_str, item_key, Meta};
use crate::spinner::Spinner;

pub fn run(name: Option<String>, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let mut content = String::new();
    io::stdin().read_to_string(&mut content)?;

    if content.is_empty() {
        bail!("標準入力が空です");
    }

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートから取得中...", !debug);
        repo.pull()?;
        s.done("");
    }

    let name_ref = name.as_deref();
    let key = item_key(name_ref);
    let rel_path = item_file_path(name_ref);
    let abs_path = repo_dir.join(&rel_path);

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

    {
        let s = Spinner::new_if("リモートへプッシュ中...", !debug);
        repo.push()?;
        s.done("");
    }

    if let Some(n) = &name {
        eprintln!("テキスト '{}' を共有しました。", n);
    } else {
        eprintln!("無名テキストを共有しました。");
    }

    Ok(())
}
