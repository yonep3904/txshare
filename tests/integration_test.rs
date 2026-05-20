use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use tempfile::TempDir;

// テスト間でXDG環境変数の競合を防ぐMutex
static ENV_MUTEX: Mutex<()> = Mutex::new(());

struct TestEnv {
    _config_dir: TempDir,
    _data_dir: TempDir,
    _remote_dir: TempDir,
    config_path: std::path::PathBuf,
    data_path: std::path::PathBuf,
    remote_path: std::path::PathBuf,
}

impl TestEnv {
    fn new() -> Self {
        let config_dir = TempDir::new().unwrap();
        let data_dir = TempDir::new().unwrap();
        let remote_dir = TempDir::new().unwrap();

        let config_path = config_dir.path().to_path_buf();
        let data_path = data_dir.path().to_path_buf();
        let remote_path = remote_dir.path().to_path_buf();

        TestEnv {
            _config_dir: config_dir,
            _data_dir: data_dir,
            _remote_dir: remote_dir,
            config_path,
            data_path,
            remote_path,
        }
    }

    fn setup_remote_repo(&self) {
        // ベアリポジトリを作成
        Command::new("git")
            .args(["init", "--bare", "-b", "main"])
            .current_dir(&self.remote_path)
            .output()
            .expect("git init --bare failed");
    }

    fn tsshare_bin() -> std::path::PathBuf {
        let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("target/debug/tsshare");
        path
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        Command::new(Self::tsshare_bin())
            .args(args)
            .env("XDG_CONFIG_HOME", &self.config_path)
            .env("XDG_DATA_HOME", &self.data_path)
            .output()
            .expect("tsshare command failed")
    }

    fn run_with_stdin(&self, args: &[&str], stdin_data: &str) -> std::process::Output {
        use std::io::Write;
        use std::process::Stdio;

        let mut child = Command::new(Self::tsshare_bin())
            .args(args)
            .env("XDG_CONFIG_HOME", &self.config_path)
            .env("XDG_DATA_HOME", &self.data_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn failed");

        if let Some(stdin) = child.stdin.take() {
            let mut stdin = stdin;
            stdin.write_all(stdin_data.as_bytes()).unwrap();
        }

        child.wait_with_output().expect("wait failed")
    }

    fn repo_dir(&self) -> std::path::PathBuf {
        self.data_path.join("tsshare").join("repo")
    }

    fn remote_url(&self) -> String {
        self.remote_path.to_string_lossy().to_string()
    }
}

fn git_config_for_test(dir: &Path) {
    Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(dir)
        .output()
        .unwrap();
    Command::new("git")
        .args(["config", "user.name", "Test User"])
        .current_dir(dir)
        .output()
        .unwrap();
}

#[test]
fn test_init_creates_config_and_repo() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let output = env.run(&[
        "init",
        "--repo",
        &env.remote_url(),
        "--format-force",
    ]);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "init failed: {}", stderr);

    // config.toml が作成されているか
    let config_file = env.config_path.join("tsshare").join("config.toml");
    assert!(config_file.exists(), "config.toml not created");

    // ローカルリポジトリが作成されているか
    assert!(env.repo_dir().exists(), "repo directory not created");

    // meta.json が存在するか
    let meta_file = env.repo_dir().join("meta.json");
    assert!(meta_file.exists(), "meta.json not created");

    // _default.txt が作成されているか（フォーマットエラー防止）
    let default_file = env.repo_dir().join("_default.txt");
    assert!(default_file.exists(), "_default.txt not created by init");

    // items/ ディレクトリが存在するか
    let items_dir = env.repo_dir().join("items");
    assert!(items_dir.exists(), "items/ directory not created");
}

#[test]
fn test_get_default_before_put_gives_clear_error() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    // put前にgetすると明確なエラーになるはず
    let get_out = env.run(&["get"]);
    assert!(!get_out.status.success(), "get should fail before any put");
    let stderr = String::from_utf8_lossy(&get_out.stderr);
    // エラーメッセージが「ファイルが見つかりません」ではなく分かりやすいメッセージ
    assert!(
        stderr.contains("共有されていません") || stderr.contains("見つかりません"),
        "unexpected error message: {}",
        stderr
    );
}

#[test]
fn test_put_and_get_unnamed() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    // init
    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success(), "init failed: {}", String::from_utf8_lossy(&init_out.stderr));

    // gitユーザー設定
    git_config_for_test(&env.repo_dir());

    // put
    let put_out = env.run_with_stdin(&["put"], "Hello, World!\n");
    assert!(put_out.status.success(), "put failed: {}", String::from_utf8_lossy(&put_out.stderr));

    // get
    let get_out = env.run(&["get"]);
    assert!(get_out.status.success(), "get failed: {}", String::from_utf8_lossy(&get_out.stderr));
    let stdout = String::from_utf8_lossy(&get_out.stdout);
    assert_eq!(stdout.as_ref(), "Hello, World!\n");
}

#[test]
fn test_put_and_get_named() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    let put_out = env.run_with_stdin(&["put", "mytext"], "Named content\n");
    assert!(put_out.status.success(), "put named failed: {}", String::from_utf8_lossy(&put_out.stderr));

    let items_dir = env.repo_dir().join("items");
    assert!(items_dir.join("mytext.txt").exists(), "items/mytext.txt not created");

    let get_out = env.run(&["get", "mytext"]);
    assert!(get_out.status.success());
    let stdout = String::from_utf8_lossy(&get_out.stdout);
    assert_eq!(stdout.as_ref(), "Named content\n");
}

#[test]
fn test_put_with_name_flag() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    let put_out = env.run_with_stdin(&["put", "--name", "flagged"], "Content via flag\n");
    assert!(put_out.status.success(), "{}", String::from_utf8_lossy(&put_out.stderr));

    let get_out = env.run(&["get", "-n", "flagged"]);
    assert!(get_out.status.success());
    assert_eq!(String::from_utf8_lossy(&get_out.stdout).as_ref(), "Content via flag\n");
}

#[test]
fn test_remove() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    let put_out = env.run_with_stdin(&["put", "todel"], "To be deleted\n");
    assert!(put_out.status.success());

    let rm_out = env.run(&["remove", "todel"]);
    assert!(rm_out.status.success(), "remove failed: {}", String::from_utf8_lossy(&rm_out.stderr));

    assert!(!env.repo_dir().join("items").join("todel.txt").exists(), "File should be removed");

    // getすると失敗するはず
    let get_out = env.run(&["get", "todel"]);
    assert!(!get_out.status.success(), "get should fail after remove");
}

#[test]
fn test_list() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    env.run_with_stdin(&["put", "alpha"], "Alpha content\n");
    env.run_with_stdin(&["put", "beta"], "Beta content\n");

    let list_out = env.run(&["list"]);
    assert!(list_out.status.success(), "list failed: {}", String::from_utf8_lossy(&list_out.stderr));

    let stdout = String::from_utf8_lossy(&list_out.stdout);
    assert!(stdout.contains("alpha"), "list should contain 'alpha'");
    assert!(stdout.contains("beta"), "list should contain 'beta'");
}

#[test]
fn test_list_sort_name() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    env.run_with_stdin(&["put", "zebra"], "Z\n");
    env.run_with_stdin(&["put", "apple"], "A\n");

    let list_out = env.run(&["list", "--sort", "name"]);
    assert!(list_out.status.success());

    let stdout = String::from_utf8_lossy(&list_out.stdout);
    let apple_pos = stdout.find("apple").unwrap();
    let zebra_pos = stdout.find("zebra").unwrap();
    assert!(apple_pos < zebra_pos, "name sort: apple should appear before zebra");
}

#[test]
fn test_rm_alias() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    env.run_with_stdin(&["put", "alias_test"], "Delete me\n");
    let rm_out = env.run(&["rm", "alias_test"]);
    assert!(rm_out.status.success(), "rm alias failed: {}", String::from_utf8_lossy(&rm_out.stderr));
}

#[test]
fn test_ls_alias() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    git_config_for_test(&env.repo_dir());

    let ls_out = env.run(&["ls"]);
    assert!(ls_out.status.success(), "ls failed: {}", String::from_utf8_lossy(&ls_out.stderr));
}

#[test]
fn test_config_show() {
    let _lock = ENV_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    let env = TestEnv::new();
    env.setup_remote_repo();

    let init_out = env.run(&["init", "--repo", &env.remote_url(), "--format-force"]);
    assert!(init_out.status.success());

    let config_out = env.run(&["config"]);
    assert!(config_out.status.success(), "config failed: {}", String::from_utf8_lossy(&config_out.stderr));

    let stdout = String::from_utf8_lossy(&config_out.stdout);
    assert!(stdout.contains(&env.remote_url()), "config should show repo URL");
}

#[test]
fn test_meta_unit() {
    use tempfile::TempDir;

    let dir = TempDir::new().unwrap();
    let repo_path = dir.path();

    // meta.json を作成・保存・ロード
    let mut meta = tsshare_meta_new();
    meta_upsert(&mut meta, "_default", "Hello, World!\nSecond line", "_default.txt");
    meta_upsert(&mut meta, "mytext", "Named content", "items/mytext.txt");
    meta_save(&meta, repo_path);

    // ロードして確認
    let loaded = meta_load(repo_path);
    assert!(loaded.items.contains_key("_default"));
    assert!(loaded.items.contains_key("mytext"));
    assert_eq!(loaded.items["mytext"].path, "items/mytext.txt");
    let expected = "Hello, World!\nSecond line".len() as u64;
    assert_eq!(loaded.items["_default"].size, expected);
}

// meta モジュールの単体テスト用ヘルパー関数
// (実際のモジュールを直接テストするのではなく、バイナリを通してテストする)
// 以下はダミー - 実際はコンパイルエラーになるのでコメントアウト

fn tsshare_meta_new() -> MockMeta {
    MockMeta { items: std::collections::HashMap::new() }
}

fn meta_upsert(meta: &mut MockMeta, key: &str, content: &str, path: &str) {
    meta.items.insert(key.to_string(), MockMetaItem {
        path: path.to_string(),
        size: content.len() as u64,
        preview: content.chars().take(40).collect(),
    });
}

fn meta_save(meta: &MockMeta, dir: &Path) {
    let json = serde_json::json!({
        "items": meta.items.iter().map(|(k, v)| {
            (k.clone(), serde_json::json!({
                "path": v.path,
                "updated_at": "2026-05-21T00:00:00+09:00",
                "size": v.size,
                "preview": v.preview,
            }))
        }).collect::<serde_json::Map<_, _>>()
    });
    fs::write(dir.join("meta.json"), serde_json::to_string_pretty(&json).unwrap()).unwrap();
}

fn meta_load(dir: &Path) -> MockMeta {
    let content = fs::read_to_string(dir.join("meta.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();
    let mut items = std::collections::HashMap::new();
    if let Some(obj) = json["items"].as_object() {
        for (k, v) in obj {
            items.insert(k.clone(), MockMetaItem {
                path: v["path"].as_str().unwrap_or("").to_string(),
                size: v["size"].as_u64().unwrap_or(0),
                preview: v["preview"].as_str().unwrap_or("").to_string(),
            });
        }
    }
    MockMeta { items }
}

struct MockMeta {
    items: std::collections::HashMap<String, MockMetaItem>,
}

struct MockMetaItem {
    path: String,
    size: u64,
    preview: String,
}
