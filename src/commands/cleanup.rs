use anyhow::Result;
use std::io::{self, BufRead, Write};

use crate::config::{self, Config};
use crate::git::GitRepo;

pub fn run(debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    eprintln!("この操作はリポジトリの全履歴を削除し、現在のファイルのみを含む新しい履歴を作成します。");
    eprintln!("この操作は元に戻せません。続行しますか？ [y/N]: ");
    io::stdout().flush()?;

    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;

    if !line.trim().eq_ignore_ascii_case("y") {
        eprintln!("クリーンアップをキャンセルしました。");
        return Ok(());
    }

    let repo = GitRepo::new(&repo_dir, debug);

    eprintln!("リモートリポジトリと同期しています...");
    repo.pull()?;

    eprintln!("履歴をクリーンアップしています...");

    // 孤立ブランチを作成して現在のファイルのみをコミット
    repo.checkout_orphan("_cleanup_temp")?;
    repo.add_all()?;
    repo.commit("cleanup: squash all history")?;

    // main ブランチを削除して temp を main に改名
    repo.branch_delete("main")?;
    repo.branch_rename("_cleanup_temp", "main")?;

    eprintln!("リモートリポジトリにforce pushしています...");
    repo.push_force()?;

    eprintln!("クリーンアップが完了しました。");
    Ok(())
}
