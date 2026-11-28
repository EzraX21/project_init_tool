//! 命令行集成测试：不依赖真实工具链，只验证参数、计划与模板落盘。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_project-init-tool")
}

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new(name: &str) -> Self {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        let path = base.join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("无法启动 project-init-tool")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn help_lists_options() {
    let dir = TestDir::new("help");
    let output = run(dir.path(), &["--help"]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("project-init-tool"));
    assert!(text.contains("--lang"));
    assert!(text.contains("--dry-run"));
}

#[test]
fn list_langs_shows_all_stacks() {
    let dir = TestDir::new("list-langs");
    let output = run(dir.path(), &["--list-langs"]);
    assert!(output.status.success());
    let text = stdout(&output);
    for id in ["python", "rust", "go", "java", "js", "ts", "csharp"] {
        assert!(text.contains(id), "缺少 {id}：{text}");
    }
}

#[test]
fn rejects_invalid_project_name() {
    let dir = TestDir::new("bad-name");
    let output = run(dir.path(), &["-n", "1bad", "-l", "rust", "--yes"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("项目名称无效"));
}

#[test]
fn requires_name_without_tty() {
    let dir = TestDir::new("no-name");
    let output = run(dir.path(), &["-l", "rust"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--name"));
}

#[test]
fn requires_language_without_tty() {
    let dir = TestDir::new("no-lang");
    let output = run(dir.path(), &["-n", "demo"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--lang"));
}

#[test]
fn rejects_unknown_language() {
    let dir = TestDir::new("unknown-lang");
    let output = run(dir.path(), &["-n", "demo", "-l", "cobol", "--yes"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("invalid value") || stderr(&output).contains("无效"),
        "stderr: {}",
        stderr(&output)
    );
}

#[test]
fn dry_run_prints_plan_without_touching_disk() {
    let dir = TestDir::new("dry-run");
    let output = run(dir.path(), &["-n", "demo", "-l", "rust,go", "--dry-run"]);
    assert!(output.status.success());
    let text = stdout(&output);
    assert!(text.contains("cargo init"));
    assert!(text.contains("go mod init"));
    assert!(text.contains("dry-run"));
    assert!(!dir.path().join("demo").exists());
}

#[test]
fn generates_java_project() {
    let dir = TestDir::new("java");
    let output = run(dir.path(), &["-n", "my_app", "-l", "java", "--yes"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));

    let root = dir.path().join("my_app");
    let settings = fs::read_to_string(root.join("settings.gradle.kts")).unwrap();
    assert!(settings.contains("rootProject.name = \"my_app\""));

    let build = fs::read_to_string(root.join("build.gradle.kts")).unwrap();
    assert!(build.contains("mainClass.set(\"my_app.Main\")"));

    let main = fs::read_to_string(root.join("src/main/java/my_app/Main.java")).unwrap();
    assert!(main.contains("package my_app;"));
    assert!(main.contains("class Main"));

    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("# my_app"));
    assert!(readme.contains("Java"));

    let gitignore = fs::read_to_string(root.join(".gitignore")).unwrap();
    assert!(gitignore.contains(".gradle/"));
    assert!(gitignore.contains("build/"));
}

#[test]
fn generates_typescript_project() {
    let dir = TestDir::new("ts");
    let output = run(dir.path(), &["-n", "web_app", "-l", "ts", "--yes"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));

    let root = dir.path().join("web_app");
    let package = fs::read_to_string(root.join("package.json")).unwrap();
    assert!(package.contains("\"name\": \"web-app\""));
    assert!(package.contains("typescript"));

    let tsconfig = fs::read_to_string(root.join("tsconfig.json")).unwrap();
    assert!(tsconfig.contains("\"strict\": true"));

    assert!(root.join("src/index.ts").exists());
    let gitignore = fs::read_to_string(root.join(".gitignore")).unwrap();
    assert!(gitignore.contains("node_modules/"));
}

#[test]
fn generates_javascript_project() {
    let dir = TestDir::new("js");
    let output = run(dir.path(), &["-n", "web_app", "-l", "js", "--yes"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));

    let root = dir.path().join("web_app");
    assert!(root.join("src/index.js").exists());
    assert!(!root.join("tsconfig.json").exists());
}

#[test]
fn refuses_non_empty_target_without_force() {
    let dir = TestDir::new("non-empty");
    let root = dir.path().join("demo");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("keep.txt"), "keep").unwrap();

    let output = run(dir.path(), &["-n", "demo", "-l", "java", "--yes"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--force"));
    assert!(!root.join("settings.gradle.kts").exists());
}

#[test]
fn force_keeps_existing_files_and_merges_gitignore() {
    let dir = TestDir::new("force");
    let root = dir.path().join("demo");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("README.md"), "custom readme\n").unwrap();
    fs::write(root.join(".gitignore"), "# mine\ncustom-entry\n").unwrap();

    let output = run(
        dir.path(),
        &["-n", "demo", "-l", "java", "--yes", "--force"],
    );
    assert!(output.status.success(), "stderr: {}", stderr(&output));

    assert_eq!(
        fs::read_to_string(root.join("README.md")).unwrap(),
        "custom readme\n"
    );
    let gitignore = fs::read_to_string(root.join(".gitignore")).unwrap();
    assert!(gitignore.contains("# mine"));
    assert!(gitignore.contains("custom-entry"));
    assert!(gitignore.contains(".gradle/"));
    assert_eq!(
        gitignore.matches("custom-entry").count(),
        1,
        "已有条目不应重复：{gitignore}"
    );
}

#[test]
fn init_git_repository_when_requested() {
    let dir = TestDir::new("git");
    let output = run(dir.path(), &["-n", "demo", "-l", "java", "--yes", "--git"]);
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert!(dir.path().join("demo/.git").exists());
}

#[test]
fn reads_language_list_from_dir_flag() {
    let dir = TestDir::new("dir-flag");
    fs::create_dir_all(dir.path().join("workspace")).unwrap();
    let output = run(
        dir.path(),
        &["-n", "demo", "-l", "java", "--dir", "workspace", "--yes"],
    );
    assert!(output.status.success(), "stderr: {}", stderr(&output));
    assert!(dir.path().join("workspace/demo/build.gradle.kts").exists());
}

#[test]
fn js_and_ts_are_mutually_exclusive() {
    let dir = TestDir::new("js-ts");
    let output = run(dir.path(), &["-n", "demo", "-l", "js,ts", "--yes"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("只能选择其一"));
    assert!(!dir.path().join("demo").exists());
}
