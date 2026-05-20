use anyhow::{bail, Result};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{Meta, DEFAULT_ITEM_FILE, ITEMS_DIR, META_FILE};

pub fn run(repo_url: Option<String>, format_force: bool, debug: bool) -> Result<()> {
    let repo_url = match repo_url {
        Some(url) => url,
        None => prompt_repo_url()?,
    };

    if repo_url.trim().is_empty() {
        bail!("リポジトリのURLが指定されていません");
    }

    let config = Config::new(repo_url.clone());
    config.save()?;
    eprintln!("設定ファイルを保存しました: {}", config::config_path()?.display());

    let repo_dir = config::repo_dir()?;

    if repo_dir.exists() {
        eprintln!("既存のローカルリポジトリを確認しています: {}", repo_dir.display());
        let repo = GitRepo::new(&repo_dir, debug);
        verify_or_format(&repo_dir, &repo, format_force, &repo_url, debug)?;
    } else {
        eprintln!("リポジトリをクローンしています: {}", repo_url);
        match GitRepo::clone(&repo_url, &repo_dir, debug) {
            Ok(repo) => {
                eprintln!("クローン完了: {}", repo_dir.display());
                verify_or_format(&repo_dir, &repo, format_force, &repo_url, debug)?;
            }
            Err(e) => {
                // clone失敗 → ローカルで初期化
                eprintln!("クローン失敗 ({}). ローカルリポジトリを初期化します。", e);
                let repo = GitRepo::init(&repo_dir, debug)?;
                repo.set_remote(&repo_url)?;
                format_repo(&repo_dir, &repo)?;
                eprintln!("ローカルリポジトリを初期化しました: {}", repo_dir.display());
            }
        }
    }

    eprintln!("初期化が完了しました。");
    Ok(())
}

fn prompt_repo_url() -> Result<String> {
    print!("リポジトリのURL (git@github.com:user/repo.git): ");
    io::stdout().flush()?;
    let stdin = io::stdin();
    let mut line = String::new();
    stdin.lock().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn verify_or_format(repo_dir: &Path, repo: &GitRepo, force: bool, _repo_url: &str, _debug: bool) -> Result<()> {
    if needs_format(repo_dir) {
        if force {
            eprintln!("リポジトリ構成が不適切です。フォーマットを実行します。");
            format_repo(repo_dir, repo)?;
        } else {
            print!("リポジトリ構成が不適切です。フォーマットを実行しますか？ [y/N]: ");
            io::stdout().flush()?;
            let stdin = io::stdin();
            let mut line = String::new();
            stdin.lock().read_line(&mut line)?;
            if line.trim().eq_ignore_ascii_case("y") {
                format_repo(repo_dir, repo)?;
            } else {
                eprintln!("フォーマットをスキップしました。");
            }
        }
    } else {
        eprintln!("リポジトリ構成は正常です。");
    }
    Ok(())
}

fn needs_format(repo_dir: &Path) -> bool {
    let meta_path = repo_dir.join(META_FILE);
    if !meta_path.exists() {
        return true;
    }
    // meta.jsonが読み込めるか確認
    Meta::load(repo_dir).is_err()
}

fn format_repo(repo_dir: &Path, repo: &GitRepo) -> Result<()> {
    // items/ ディレクトリを作成
    let items_dir = repo_dir.join(ITEMS_DIR);
    fs::create_dir_all(&items_dir)?;

    // 既存のファイルからmeta.jsonを再構築
    let meta = rebuild_meta(repo_dir)?;
    meta.save(repo_dir)?;

    repo.add_all()?;
    repo.commit("init: initialize repository structure")?;

    if repo.has_remote() {
        let _ = repo.push(); // push失敗は無視 (リモートが空の場合など)
    }

    Ok(())
}

fn rebuild_meta(repo_dir: &Path) -> Result<Meta> {
    use crate::meta::MetaItem;
    use chrono::Local;
    use std::collections::HashMap;

    let mut items = HashMap::new();

    // _default.txt を確認
    let default_path = repo_dir.join(DEFAULT_ITEM_FILE);
    if default_path.exists() {
        let content = fs::read_to_string(&default_path)?;
        let size = content.len() as u64;
        let preview = make_preview(&content);
        items.insert(
            crate::meta::DEFAULT_ITEM_KEY.to_string(),
            MetaItem {
                path: DEFAULT_ITEM_FILE.to_string(),
                updated_at: Local::now(),
                size,
                preview,
            },
        );
    }

    // items/ ディレクトリのファイルを確認
    let items_dir = repo_dir.join(ITEMS_DIR);
    if items_dir.exists() {
        for entry in fs::read_dir(&items_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("txt") {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if name.is_empty() {
                    continue;
                }
                let content = fs::read_to_string(&path)?;
                let size = content.len() as u64;
                let preview = make_preview(&content);
                let rel_path = format!("{}/{}.txt", ITEMS_DIR, name);
                items.insert(
                    name,
                    MetaItem {
                        path: rel_path,
                        updated_at: Local::now(),
                        size,
                        preview,
                    },
                );
            }
        }
    }

    Ok(Meta { items })
}

fn make_preview(content: &str) -> String {
    let first_line: String = content.lines().next().unwrap_or("").chars().take(40).collect();
    if content.len() > 40 || content.contains('\n') {
        format!("{}...", first_line)
    } else {
        first_line
    }
}
