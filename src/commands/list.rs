use anyhow::{bail, Result};

use crate::config::{self, Config};
use crate::git::GitRepo;
use crate::meta::{format_size, Meta, DEFAULT_ITEM_KEY};
use crate::spinner::Spinner;

pub fn run(sort: String, debug: bool) -> Result<()> {
    let _config = Config::load()?;
    let repo_dir = config::repo_dir()?;

    let repo = GitRepo::new(&repo_dir, debug);

    {
        let s = Spinner::new_if("リモートから取得中...", !debug);
        repo.pull()?;
        s.done("");
    }

    let meta = Meta::load(&repo_dir)?;

    if meta.items.is_empty() {
        eprintln!("共有されたテキストはありません。");
        return Ok(());
    }

    let mut items: Vec<(&String, &crate::meta::MetaItem)> = meta.items.iter().collect();

    match sort.as_str() {
        "name" => items.sort_by(|a, b| a.0.cmp(b.0)),
        "size" => items.sort_by(|a, b| b.1.size.cmp(&a.1.size)),
        "updated" | "latest" => items.sort_by(|a, b| b.1.updated_at.cmp(&a.1.updated_at)),
        other => bail!(
            "不明なソート順: '{}' (name, size, updated, latest のいずれかを指定してください)",
            other
        ),
    }

    let name_width = items
        .iter()
        .map(|(k, _)| {
            if k.as_str() == DEFAULT_ITEM_KEY {
                0
            } else {
                k.len()
            }
        })
        .max()
        .unwrap_or(0)
        .max(4);

    println!(
        "{:<name_width$}  {:<8}  {:<20}  {}",
        "NAME",
        "SIZE",
        "UPDATED",
        "PREVIEW",
        name_width = name_width
    );
    println!("{}", "-".repeat(name_width + 2 + 8 + 2 + 20 + 2 + 30));

    for (key, item) in &items {
        let display_name = if key.as_str() == DEFAULT_ITEM_KEY {
            "".to_string()
        } else {
            key.to_string()
        };
        let updated = item.updated_at.format("%Y-%m-%d %H:%M").to_string();
        let size_str = format_size(item.size);

        println!(
            "{:<name_width$}  {:<8}  {:<20}  {}",
            display_name,
            size_str,
            updated,
            item.preview,
            name_width = name_width
        );
    }

    Ok(())
}
