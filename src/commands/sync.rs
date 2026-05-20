use anyhow::Result;

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::spinner::Spinner;

pub fn run(debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートと同期中...", !debug);
        repo.pull()?;
        s.done("");
    }

    {
        let s = Spinner::new_if("リモートへプッシュ中...", !debug);
        repo.push()?;
        s.done("");
    }

    eprintln!("同期が完了しました。");
    Ok(())
}
