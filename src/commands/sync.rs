use anyhow::Result;

use crate::config::{self, Config};
use crate::git::GitRepo;

pub fn run(debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    eprintln!("リモートリポジトリと同期しています...");
    repo.pull()?;
    repo.push()?;

    eprintln!("同期が完了しました。");
    Ok(())
}
