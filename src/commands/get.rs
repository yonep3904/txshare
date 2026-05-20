use anyhow::{bail, Result};
use std::fs;
use std::io::{self, Write};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{item_file_path, item_key};

pub fn run(name: Option<String>, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    eprintln!("リモートリポジトリと同期しています...");
    repo.pull()?;

    let name_ref = name.as_deref();
    let key = item_key(name_ref);
    let abs_path = repo_dir.join(item_file_path(name_ref));

    if !abs_path.exists() {
        if name_ref.is_some() {
            bail!("テキスト '{}' が見つかりません", key);
        } else {
            bail!("無名テキストが見つかりません");
        }
    }

    let content = fs::read_to_string(&abs_path)?;
    io::stdout().write_all(content.as_bytes())?;

    Ok(())
}
