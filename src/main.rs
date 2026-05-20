mod cli;
mod commands;
mod config;
mod git;
mod meta;
mod spinner;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    if let Err(e) = run() {
        eprintln!("エラー: {:#}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let debug = cli.debug;

    match cli.command {
        Some(Commands::Init { repo, format_force }) => {
            commands::init::run(repo, format_force, debug)?;
        }

        Some(Commands::Put { positional_name, name, debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            let resolved_name = positional_name.or(name);
            commands::put::run(resolved_name, debug || cmd_debug)?;
        }

        Some(Commands::Get { positional_name, name, debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            let resolved_name = positional_name.or(name);
            commands::get::run(resolved_name, debug || cmd_debug)?;
        }

        Some(Commands::Remove { name, debug: cmd_debug }) | Some(Commands::Rm { name, debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            commands::remove::run(name, debug || cmd_debug)?;
        }

        Some(Commands::List { sort, debug: cmd_debug }) | Some(Commands::Ls { sort, debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            commands::list::run(sort, debug || cmd_debug)?;
        }

        Some(Commands::Sync { debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            commands::sync::run(debug || cmd_debug)?;
        }

        Some(Commands::Cleanup { debug: cmd_debug }) => {
            ensure_initialized(debug)?;
            commands::cleanup::run(debug || cmd_debug)?;
        }

        Some(Commands::Config { repo }) => {
            commands::config_cmd::run(repo)?;
        }

        None => {
            // サブコマンドなし: 標準入力の有無で put/get を判定
            if is_stdin_pipe() {
                ensure_initialized(debug)?;
                commands::put::run(None, debug)?;
            } else {
                ensure_initialized(debug)?;
                commands::get::run(None, debug)?;
            }
        }
    }

    Ok(())
}

fn ensure_initialized(debug: bool) -> Result<()> {
    if !config::config_exists() {
        eprintln!("設定ファイルが見つかりません。初期化を実行します。");
        commands::init::run(None, false, debug)?;
    }
    Ok(())
}

fn is_stdin_pipe() -> bool {
    use std::io::IsTerminal;
    !std::io::stdin().is_terminal()
}
