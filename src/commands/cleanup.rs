use anyhow::Result;
use std::io::{self, BufRead, Write};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::spinner::Spinner;

pub fn run(debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    eprintln!("この操作はリポジトリの全履歴を削除し、現在のファイルのみを含む新しい履歴を作成します。");
    eprint!("この操作は元に戻せません。続行しますか？ [y/N]: ");
    io::stderr().flush()?;

    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;

    if !line.trim().eq_ignore_ascii_case("y") {
        eprintln!("クリーンアップをキャンセルしました。");
        return Ok(());
    }

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートから取得中...", !debug);
        repo.pull()?;
        s.done("");
    }

    {
        let s = Spinner::new_if("履歴をクリーンアップ中...", !debug);
        repo.checkout_orphan("_cleanup_temp")?;
        repo.add_all()?;
        repo.commit("cleanup: squash all history")?;
        repo.branch_delete("main")?;
        repo.branch_rename("_cleanup_temp", "main")?;
        s.done("");
    }

    {
        let s = Spinner::new_if("リモートへプッシュ中...", !debug);
        repo.push_force()?;
        s.done("");
    }

    eprintln!("クリーンアップが完了しました。");
    Ok(())
}
