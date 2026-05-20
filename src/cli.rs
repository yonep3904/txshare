use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "tsshare",
    about = "異なる端末間でテキストを共有するシンプルなCLIツール",
    version
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(long, global = true, help = "デバッグモードを有効にする")]
    pub debug: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "設定とローカルリポジトリを初期化する")]
    Init {
        #[arg(long, help = "リポジトリのURL")]
        repo: Option<String>,

        #[arg(long, help = "確認なしでフォーマットを実行する")]
        format_force: bool,
    },

    #[command(about = "テキストを共有する (標準入力から読み込む)")]
    Put {
        #[arg(value_name = "NAME", help = "共有するテキストの名前 (位置引数)")]
        positional_name: Option<String>,

        #[arg(short = 'n', long = "name", value_name = "NAME", help = "共有するテキストの名前")]
        name: Option<String>,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "共有されたテキストを取得する")]
    Get {
        #[arg(value_name = "NAME", help = "取得するテキストの名前 (位置引数)")]
        positional_name: Option<String>,

        #[arg(short = 'n', long = "name", value_name = "NAME", help = "取得するテキストの名前")]
        name: Option<String>,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "共有されたテキストを削除する")]
    Remove {
        #[arg(help = "削除するテキストの名前")]
        name: String,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(name = "rm", about = "共有されたテキストを削除する (removeの省略形)")]
    Rm {
        #[arg(help = "削除するテキストの名前")]
        name: String,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "共有されたテキストの一覧を表示する")]
    List {
        #[arg(long, default_value = "latest", help = "ソート順 (name, size, updated, latest)")]
        sort: String,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(name = "ls", about = "共有されたテキストの一覧を表示する (listの省略形)")]
    Ls {
        #[arg(long, default_value = "latest", help = "ソート順 (name, size, updated, latest)")]
        sort: String,

        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "リモートリポジトリと同期する")]
    Sync {
        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "削除されたテキストの履歴を完全にクリーンアップする")]
    Cleanup {
        #[arg(long, help = "デバッグモードを有効にする")]
        debug: bool,
    },

    #[command(about = "現在の設定を表示または変更する")]
    Config {
        #[arg(long, help = "リポジトリのURLを変更する")]
        repo: Option<String>,
    },
}
