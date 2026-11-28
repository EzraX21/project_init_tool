//! 命令与文件写入的执行层。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use anyhow::{Result, anyhow};

/// 一条要执行的命令。
#[derive(Debug, Clone)]
pub struct Command {
    program: String,
    args: Vec<String>,
    /// 若该相对路径已存在（相对项目根目录），跳过此命令。
    skip_if: Option<PathBuf>,
}

impl Command {
    pub fn new<I, S>(program: impl Into<String>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
            skip_if: None,
        }
    }

    /// 当项目内已有某个文件时跳过该命令，避免重复初始化。
    pub fn skip_if(mut self, relative_path: impl Into<PathBuf>) -> Self {
        self.skip_if = Some(relative_path.into());
        self
    }

    pub fn display(&self) -> String {
        let mut out = self.program.clone();
        for arg in &self.args {
            out.push(' ');
            out.push_str(&quote(arg));
        }
        out
    }
}

fn quote(arg: &str) -> String {
    let needs_quote = arg.is_empty()
        || arg
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '\'' | '"' | '$' | '`' | '\\'));
    if needs_quote {
        format!("{arg:?}")
    } else {
        arg.to_string()
    }
}

/// 一个要写入的文件。
#[derive(Debug, Clone)]
pub struct GeneratedFile {
    pub path: PathBuf,
    pub content: String,
    /// 为 `true` 时允许覆盖已存在的文件。
    pub overwrite: bool,
}

impl GeneratedFile {
    pub fn new(path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
            overwrite: false,
        }
    }

    pub fn overwrite(path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
            overwrite: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Skipped,
    DryRun,
}

/// 负责真正落盘；`dry_run` 时只打印。
pub struct Executor {
    dry_run: bool,
    verbose: bool,
}

impl Executor {
    pub fn new(dry_run: bool, verbose: bool) -> Self {
        Self { dry_run, verbose }
    }

    pub fn write(&self, root: &Path, file: &GeneratedFile) -> Result<Outcome> {
        if file.path.is_absolute() {
            return Err(anyhow!("生成路径必须是相对路径：{}", file.path.display()));
        }

        let full = root.join(&file.path);
        if full.exists() && !file.overwrite {
            println!("      · {} 已存在，跳过", file.path.display());
            return Ok(Outcome::Skipped);
        }

        let symbol = if full.exists() { '~' } else { '+' };
        println!("      {symbol} {}", file.path.display());
        if self.dry_run {
            return Ok(Outcome::DryRun);
        }

        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| anyhow!("创建目录 {} 失败：{err}", parent.display()))?;
        }
        fs::write(&full, &file.content)
            .map_err(|err| anyhow!("写入 {} 失败：{err}", full.display()))?;
        Ok(Outcome::Done)
    }

    pub fn run(&self, root: &Path, command: &Command) -> Result<Outcome> {
        if let Some(relative) = &command.skip_if {
            if root.join(relative).exists() {
                println!(
                    "      · {} 已存在，跳过：{}",
                    relative.display(),
                    command.display()
                );
                return Ok(Outcome::Skipped);
            }
        }

        println!("      → {}", command.display());
        if self.dry_run {
            return Ok(Outcome::DryRun);
        }

        let output = ProcessCommand::new(&command.program)
            .args(&command.args)
            .current_dir(root)
            .output()
            .map_err(|err| match err.kind() {
                io::ErrorKind::NotFound => missing_tool_error(&command.program),
                _ => anyhow!("执行 `{}` 失败：{err}", command.display()),
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            let status = match output.status.code() {
                Some(code) => format!("退出码 {code}"),
                None => "被信号终止".to_string(),
            };
            let mut message = format!("命令失败（{status}）：{}", command.display());

            if let Some(hint) = extra_hint(&command.program, &stderr) {
                message.push_str(&format!("\n提示：{hint}"));
            }

            let detail = if stderr.trim().is_empty() {
                stdout.trim()
            } else {
                stderr.trim()
            };
            if !detail.is_empty() {
                message.push('\n');
                for line in detail.lines().take(20) {
                    message.push_str("  ");
                    message.push_str(line);
                    message.push('\n');
                }
            }
            return Err(anyhow!(message));
        }

        if self.verbose {
            for (label, text) in [("stdout", &stdout), ("stderr", &stderr)] {
                if !text.trim().is_empty() {
                    for line in text.trim_end().lines() {
                        println!("        [{label}] {line}");
                    }
                }
            }
        }

        Ok(Outcome::Done)
    }
}

fn missing_tool_error(program: &str) -> anyhow::Error {
    match install_hint(program) {
        Some(hint) => anyhow!("找不到命令 `{program}`，请先安装 {hint}"),
        None => anyhow!("找不到命令 `{program}`，请确认它已安装并在 PATH 中"),
    }
}

fn install_hint(program: &str) -> Option<&'static str> {
    match program {
        "uv" => Some("uv（https://docs.astral.sh/uv/getting-started/installation/）"),
        "cargo" => Some("Rust 工具链（https://rustup.rs/）"),
        "go" => Some("Go（https://go.dev/dl/）"),
        "dotnet" => Some(".NET SDK（https://dotnet.microsoft.com/download）"),
        "git" => Some("Git（https://git-scm.com/downloads）"),
        "gradle" => Some("Gradle（https://gradle.org/install/）"),
        "npm" => Some("Node.js（https://nodejs.org/）"),
        _ => None,
    }
}

fn extra_hint(program: &str, stderr: &str) -> Option<&'static str> {
    if program == "dotnet" && stderr.contains("No .NET SDKs were found") {
        Some("当前只安装了 .NET 运行时，`dotnet new` 需要 .NET SDK")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_command_and_quotes_spaces() {
        let command = Command::new("tool", ["run", "a b", "--flag"]);
        assert_eq!(command.display(), "tool run \"a b\" --flag");
    }

    fn temp_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "project-init-tool-test-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn writes_file_and_skips_existing() {
        let root = temp_root("exec-write");

        let executor = Executor::new(false, false);
        let file = GeneratedFile::new("sub/hello.txt", "hi");
        assert_eq!(executor.write(&root, &file).unwrap(), Outcome::Done);
        assert_eq!(
            fs::read_to_string(root.join("sub/hello.txt")).unwrap(),
            "hi"
        );
        assert_eq!(executor.write(&root, &file).unwrap(), Outcome::Skipped);
        assert_eq!(
            executor
                .write(&root, &GeneratedFile::overwrite("sub/hello.txt", "bye"))
                .unwrap(),
            Outcome::Done
        );
        assert_eq!(
            fs::read_to_string(root.join("sub/hello.txt")).unwrap(),
            "bye"
        );
    }

    #[test]
    fn dry_run_writes_nothing() {
        let root = temp_root("exec-dry");

        let executor = Executor::new(true, false);
        let file = GeneratedFile::new("x.txt", "data");
        assert_eq!(executor.write(&root, &file).unwrap(), Outcome::DryRun);
        assert!(!root.join("x.txt").exists());
    }

    #[test]
    fn skips_command_when_marker_exists() {
        let root = temp_root("exec-skip");
        fs::write(root.join("marker"), "").unwrap();

        let executor = Executor::new(false, false);
        let command = Command::new("definitely-not-a-real-binary-xyz", ["x"]).skip_if("marker");
        assert_eq!(executor.run(&root, &command).unwrap(), Outcome::Skipped);
    }

    #[test]
    fn reports_missing_tool() {
        let root = temp_root("exec-missing");

        let executor = Executor::new(false, false);
        let command = Command::new("definitely-not-a-real-binary-xyz", ["x"]);
        let err = executor.run(&root, &command).unwrap_err().to_string();
        assert!(err.contains("找不到命令"));
    }
}
