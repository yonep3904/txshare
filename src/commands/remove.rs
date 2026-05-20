use anyhow::{bail, Result};
use std::fs;

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{item_file_path, item_key, Meta};
use crate::spinner::Spinner;

pub fn run(name: String, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートから取得中...", !debug);
        repo.pull()?;
        s.done("");
    }

    let key = item_key(Some(&name));
    let abs_path = repo_dir.join(item_file_path(Some(&name)));

    if !abs_path.exists() {
        bail!("テキスト '{}' が見つかりません", name);
    }

    fs::remove_file(&abs_path)?;

    let mut meta = Meta::load(&repo_dir)?;
    if !meta.remove(&key) {
        eprintln!("警告: meta.jsonに '{}' のエントリがありませんでした", key);
    }
    meta.save(&repo_dir)?;

    repo.add_all()?;
    repo.commit(&format!("remove: delete {}", key))?;

    {
        let s = Spinner::new_if("リモートへプッシュ中...", !debug);
        repo.push()?;
        s.done("");
    }

    eprintln!("テキスト '{}' を削除しました。", name);
    Ok(())
}
