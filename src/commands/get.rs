use anyhow::{bail, Result};
use std::fs;
use std::io::{self, Write};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{item_file_path, item_key, Meta};
use crate::spinner::Spinner;

pub fn run(name: Option<String>, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートから取得中...", !debug);
        repo.pull()?;
        s.done("");
    }

    let name_ref = name.as_deref();
    let key = item_key(name_ref);

    // meta.json を source of truth として確認
    let meta = Meta::load(&repo_dir)?;
    if !meta.items.contains_key(&key) {
        if name_ref.is_some() {
            bail!("テキスト '{}' が見つかりません", key);
        } else {
            bail!("無名テキストはまだ共有されていません。`tsshare put` でテキストを共有してください。");
        }
    }

    let abs_path = repo_dir.join(item_file_path(name_ref));
    if !abs_path.exists() {
        bail!("ファイルが見つかりません: {}", abs_path.display());
    }

    let content = fs::read_to_string(&abs_path)?;
    io::stdout().write_all(content.as_bytes())?;

    Ok(())
}
