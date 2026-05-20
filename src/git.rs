use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::{Command, Output};

pub struct GitRepo {
    pub path: std::path::PathBuf,
    pub debug: bool,
}

impl GitRepo {
    pub fn new(path: impl Into<std::path::PathBuf>, debug: bool) -> Self {
        GitRepo {
            path: path.into(),
            debug,
        }
    }

    fn run(&self, args: &[&str]) -> Result<Output> {
        if self.debug {
            eprintln!("[debug] git {} (in {})", args.join(" "), self.path.display());
        }
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.path)
            .output()
            .with_context(|| format!("git {} の実行に失敗しました", args.join(" ")))?;
        if self.debug && !output.stdout.is_empty() {
            eprintln!("[debug] stdout: {}", String::from_utf8_lossy(&output.stdout).trim());
        }
        if self.debug && !output.stderr.is_empty() {
            eprintln!("[debug] stderr: {}", String::from_utf8_lossy(&output.stderr).trim());
        }
        Ok(output)
    }

    fn run_checked(&self, args: &[&str]) -> Result<String> {
        let output = self.run(args)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git {} が失敗しました:\n{}", args.join(" "), stderr.trim());
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn clone(url: &str, dest: &Path, debug: bool) -> Result<GitRepo> {
        if debug {
            eprintln!("[debug] git clone {} {}", url, dest.display());
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let output = Command::new("git")
            .args(["clone", url, &dest.to_string_lossy()])
            .output()
            .with_context(|| format!("git clone {} の実行に失敗しました", url))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git clone が失敗しました:\n{}", stderr.trim());
        }
        Ok(GitRepo::new(dest, debug))
    }

    pub fn init(path: &Path, debug: bool) -> Result<GitRepo> {
        std::fs::create_dir_all(path)?;
        if debug {
            eprintln!("[debug] git init {}", path.display());
        }
        let output = Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(path)
            .output()
            .context("git init の実行に失敗しました")?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git init が失敗しました:\n{}", stderr.trim());
        }
        Ok(GitRepo::new(path, debug))
    }

    pub fn set_remote(&self, url: &str) -> Result<()> {
        let remotes = self.run_checked(&["remote"])?;
        if remotes.split_whitespace().any(|r| r == "origin") {
            self.run_checked(&["remote", "set-url", "origin", url])?;
        } else {
            self.run_checked(&["remote", "add", "origin", url])?;
        }
        Ok(())
    }

    pub fn pull(&self) -> Result<()> {
        let output = self.run(&["pull", "--rebase", "origin", "main"])?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            // rebase conflict
            if stderr.contains("conflict") || stdout.contains("conflict") || stderr.contains("CONFLICT") {
                bail!(
                    "マージコンフリクトが発生しました。手動で解決してください。\n{}",
                    stderr.trim()
                );
            }
            bail!("git pull が失敗しました:\n{}", stderr.trim());
        }
        Ok(())
    }

    pub fn add_all(&self) -> Result<()> {
        self.run_checked(&["add", "-A"])?;
        Ok(())
    }

    pub fn commit(&self, message: &str) -> Result<()> {
        let output = self.run(&["commit", "-m", message])?;
        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            // "nothing to commit" は正常
            if stdout.contains("nothing to commit") || stdout.contains("nothing added to commit") {
                return Ok(());
            }
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("git commit が失敗しました:\n{}", stderr.trim());
        }
        Ok(())
    }

    pub fn push(&self) -> Result<()> {
        self.run_checked(&["push", "origin", "main"])?;
        Ok(())
    }

    pub fn push_force(&self) -> Result<()> {
        self.run_checked(&["push", "--force", "origin", "main"])?;
        Ok(())
    }

    pub fn checkout_orphan(&self, branch: &str) -> Result<()> {
        self.run_checked(&["checkout", "--orphan", branch])?;
        Ok(())
    }

    pub fn branch_delete(&self, branch: &str) -> Result<()> {
        self.run_checked(&["branch", "-D", branch])?;
        Ok(())
    }

    pub fn branch_rename(&self, old: &str, new: &str) -> Result<()> {
        self.run_checked(&["branch", "-m", old, new])?;
        Ok(())
    }

    pub fn has_remote(&self) -> bool {
        self.run(&["remote"])
            .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(false)
    }

    pub fn _has_commits(&self) -> bool {
        self.run(&["rev-parse", "HEAD"])
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}
