//! 包管理器偏好与配置文件。
//!
//! 默认使用各语言最现代的项目管理工具：Python 用 uv，Java 用 Gradle，
//! JavaScript/TypeScript 用 pnpm。可以在配置文件里长期修改，也可以用
//! `--pm <语言>=<包管理器>` 临时覆盖。
//!
//! 配置文件读取顺序（后者覆盖前者）：
//! 1. 内置默认值
//! 2. 用户配置：`$XDG_CONFIG_HOME/project-init-tool/config.toml`
//! 3. 项目配置：`./project-init.toml`
//! 4. 命令行 `--pm`
//!
//! 显式指定 `--config <FILE>` 时只读取该文件，不再读取上面两个默认位置。

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;

/// Python 包管理器。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PythonPm {
    Uv,
    Poetry,
    Pdm,
}

impl PythonPm {
    pub const ALL: [PythonPm; 3] = [PythonPm::Uv, PythonPm::Poetry, PythonPm::Pdm];

    pub fn id(self) -> &'static str {
        match self {
            PythonPm::Uv => "uv",
            PythonPm::Poetry => "poetry",
            PythonPm::Pdm => "pdm",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PythonPm::Uv => "uv",
            PythonPm::Poetry => "Poetry",
            PythonPm::Pdm => "PDM",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "uv" => Some(PythonPm::Uv),
            "poetry" => Some(PythonPm::Poetry),
            "pdm" => Some(PythonPm::Pdm),
            _ => None,
        }
    }
}

/// Java 构建/依赖管理工具。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JavaPm {
    Gradle,
    Maven,
}

impl JavaPm {
    pub const ALL: [JavaPm; 2] = [JavaPm::Gradle, JavaPm::Maven];

    pub fn id(self) -> &'static str {
        match self {
            JavaPm::Gradle => "gradle",
            JavaPm::Maven => "maven",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            JavaPm::Gradle => "Gradle",
            JavaPm::Maven => "Maven",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "gradle" => Some(JavaPm::Gradle),
            "maven" | "mvn" => Some(JavaPm::Maven),
            _ => None,
        }
    }
}

/// JavaScript / TypeScript 包管理器。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JsPm {
    Pnpm,
    Npm,
    Yarn,
    Bun,
}

impl JsPm {
    pub const ALL: [JsPm; 4] = [JsPm::Pnpm, JsPm::Npm, JsPm::Yarn, JsPm::Bun];

    pub fn id(self) -> &'static str {
        match self {
            JsPm::Pnpm => "pnpm",
            JsPm::Npm => "npm",
            JsPm::Yarn => "yarn",
            JsPm::Bun => "bun",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            JsPm::Pnpm => "pnpm",
            JsPm::Npm => "npm",
            JsPm::Yarn => "Yarn",
            JsPm::Bun => "Bun",
        }
    }

    /// 运行 package.json 脚本的命令。
    pub fn run(self, script: &str) -> String {
        match self {
            JsPm::Npm if script == "start" => "npm start".to_string(),
            JsPm::Npm => format!("npm run {script}"),
            JsPm::Bun => format!("bun run {script}"),
            JsPm::Pnpm | JsPm::Yarn if script == "start" => format!("{} start", self.id()),
            JsPm::Pnpm | JsPm::Yarn => format!("{} {script}", self.id()),
        }
    }

    /// 安装依赖的命令。
    pub fn install(self) -> String {
        match self {
            JsPm::Pnpm => "pnpm install".to_string(),
            JsPm::Npm => "npm install".to_string(),
            JsPm::Yarn => "yarn install".to_string(),
            JsPm::Bun => "bun install".to_string(),
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "pnpm" => Some(JsPm::Pnpm),
            "npm" => Some(JsPm::Npm),
            "yarn" => Some(JsPm::Yarn),
            "bun" => Some(JsPm::Bun),
            _ => None,
        }
    }
}

impl fmt::Display for PythonPm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl fmt::Display for JavaPm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl fmt::Display for JsPm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// 生效的包管理器组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub python: PythonPm,
    pub java: JavaPm,
    pub javascript: JsPm,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            python: PythonPm::Uv,
            java: JavaPm::Gradle,
            javascript: JsPm::Pnpm,
        }
    }
}

/// 某个取值来自哪里。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Default,
    File(PathBuf),
    Cli,
}

impl Origin {
    fn describe(&self) -> String {
        match self {
            Origin::Default => "默认".to_string(),
            Origin::File(path) => format!("配置文件 {}", path.display()),
            Origin::Cli => "命令行 --pm".to_string(),
        }
    }
}

/// 三组取值的来源。
#[derive(Debug, Clone)]
pub struct Origins {
    pub python: Origin,
    pub java: Origin,
    pub javascript: Origin,
}

impl Default for Origins {
    fn default() -> Self {
        Self {
            python: Origin::Default,
            java: Origin::Default,
            javascript: Origin::Default,
        }
    }
}

/// 读取配置后的结果。
#[derive(Debug, Default)]
pub struct LoadedConfig {
    pub settings: Settings,
    pub origins: Origins,
    pub files: Vec<PathBuf>,
    pub explicit: Option<PathBuf>,
}

/// 配置文件结构。
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    #[serde(default)]
    pub package_managers: PackageManagerConfig,
}

/// `[package_managers]` 表。
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageManagerConfig {
    #[serde(default)]
    pub python: Option<PythonPm>,
    #[serde(default)]
    pub java: Option<JavaPm>,
    #[serde(default)]
    pub javascript: Option<JsPm>,
}

/// 命令行 `--pm` 的解析结果。
#[derive(Debug, Clone, Copy)]
pub enum PmOverride {
    Python(PythonPm),
    Java(JavaPm),
    JavaScript(JsPm),
}

/// 默认配置文件内容，`--init-config` 写入的就是它。
pub const DEFAULT_CONFIG: &str = r#"# project-init-tool 配置文件
#
# 命令行 --pm 的优先级高于本文件。
# 可选值：
#   python     = "uv" | "poetry" | "pdm"
#   java       = "gradle" | "maven"
#   javascript = "pnpm" | "npm" | "yarn" | "bun"    # 同时作用于 JavaScript 和 TypeScript

[package_managers]
python = "uv"
java = "gradle"
javascript = "pnpm"
"#;

/// 用户配置文件路径。
pub fn user_config_path() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(
            PathBuf::from(xdg)
                .join("project-init-tool")
                .join("config.toml"),
        );
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("project-init-tool")
                .join("config.toml")
        })
}

/// 当前目录下的项目配置文件路径。
pub fn project_config_path(cwd: &Path) -> PathBuf {
    cwd.join("project-init.toml")
}

/// 读取配置文件。
fn read_file(path: &Path) -> Result<FileConfig> {
    let text =
        fs::read_to_string(path).with_context(|| format!("无法读取配置文件 {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("配置文件 {} 格式错误", path.display()))
}

impl LoadedConfig {
    fn apply(&mut self, config: FileConfig, origin: Origin) {
        if let Some(python) = config.package_managers.python {
            self.settings.python = python;
            self.origins.python = origin.clone();
        }
        if let Some(java) = config.package_managers.java {
            self.settings.java = java;
            self.origins.java = origin.clone();
        }
        if let Some(javascript) = config.package_managers.javascript {
            self.settings.javascript = javascript;
            self.origins.javascript = origin;
        }
    }

    fn apply_override(&mut self, preference: PmOverride) {
        match preference {
            PmOverride::Python(python) => {
                self.settings.python = python;
                self.origins.python = Origin::Cli;
            }
            PmOverride::Java(java) => {
                self.settings.java = java;
                self.origins.java = Origin::Cli;
            }
            PmOverride::JavaScript(javascript) => {
                self.settings.javascript = javascript;
                self.origins.javascript = Origin::Cli;
            }
        }
    }
}

/// 按优先级加载配置并应用 `--pm` 覆盖。
pub fn load(
    explicit: Option<&Path>,
    cwd: &Path,
    no_config: bool,
    overrides: &[PmOverride],
) -> Result<LoadedConfig> {
    let mut loaded = LoadedConfig::default();

    if !no_config {
        if let Some(path) = explicit {
            let config = read_file(path)?;
            loaded.files.push(path.to_path_buf());
            loaded.explicit = Some(path.to_path_buf());
            loaded.apply(config, Origin::File(path.to_path_buf()));
        } else {
            if let Some(path) = user_config_path().filter(|path| path.exists()) {
                let config = read_file(&path)?;
                loaded.files.push(path.clone());
                loaded.apply(config, Origin::File(path));
            }

            let project = project_config_path(cwd);
            if project.exists() {
                let config = read_file(&project)?;
                loaded.files.push(project.clone());
                loaded.apply(config, Origin::File(project));
            }
        }
    }

    for preference in overrides {
        loaded.apply_override(*preference);
    }

    Ok(loaded)
}

/// 解析 `--pm` 列表。
pub fn parse_overrides(specs: &[String]) -> Result<Vec<PmOverride>> {
    specs
        .iter()
        .map(|spec| parse_override(spec))
        .collect::<Result<Vec<_>>>()
}

fn parse_override(spec: &str) -> Result<PmOverride> {
    let (language, value) = spec.split_once('=').ok_or_else(|| {
        anyhow!("--pm 的格式应为 <语言>=<包管理器>，例如 python=poetry、java=maven")
    })?;
    let language = language.trim().to_ascii_lowercase();
    let value = value.trim();
    if value.is_empty() {
        bail!("--pm {language}= 缺少包管理器名称");
    }

    match language.as_str() {
        "python" | "py" => PythonPm::from_id(value)
            .map(PmOverride::Python)
            .ok_or_else(|| {
                anyhow!(
                    "不支持的 Python 包管理器 `{value}`，可选：{}",
                    join_ids(PythonPm::ALL.iter().map(|pm| pm.id()))
                )
            }),
        "java" => JavaPm::from_id(value).map(PmOverride::Java).ok_or_else(|| {
            anyhow!(
                "不支持的 Java 构建工具 `{value}`，可选：{}",
                join_ids(JavaPm::ALL.iter().map(|pm| pm.id()))
            )
        }),
        "javascript" | "js" | "node" | "typescript" | "ts" => JsPm::from_id(value)
            .map(PmOverride::JavaScript)
            .ok_or_else(|| {
                anyhow!(
                    "不支持的 JavaScript 包管理器 `{value}`，可选：{}",
                    join_ids(JsPm::ALL.iter().map(|pm| pm.id()))
                )
            }),
        other => {
            bail!("未知的语言 `{other}`，可选：python、java、javascript（也接受 py、js、ts、node）")
        }
    }
}

fn join_ids<'a>(ids: impl Iterator<Item = &'a str>) -> String {
    ids.collect::<Vec<_>>().join(", ")
}

/// 写入默认用户配置。
pub fn init_user_config(force: bool) -> Result<PathBuf> {
    let path = user_config_path()
        .ok_or_else(|| anyhow!("无法确定用户配置目录，请设置 HOME 或 XDG_CONFIG_HOME 环境变量"))?;

    if path.exists() && !force {
        bail!("配置文件已存在：{}（使用 --force 覆盖）", path.display());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("无法创建目录 {}", parent.display()))?;
    }
    fs::write(&path, DEFAULT_CONFIG)
        .with_context(|| format!("无法写入配置文件 {}", path.display()))?;
    Ok(path)
}

/// 打印 `--show-config` 的内容。
pub fn print_report(loaded: &LoadedConfig, cwd: &Path) {
    println!("包管理器：");
    println!(
        "  {:<11} {:<8} {}",
        "python",
        loaded.settings.python.id(),
        loaded.origins.python.describe()
    );
    println!(
        "  {:<11} {:<8} {}",
        "java",
        loaded.settings.java.id(),
        loaded.origins.java.describe()
    );
    println!(
        "  {:<11} {:<8} {}",
        "javascript",
        loaded.settings.javascript.id(),
        loaded.origins.javascript.describe()
    );
    println!();

    if let Some(explicit) = &loaded.explicit {
        println!("配置文件：{}（显式指定）", explicit.display());
    } else {
        println!("配置文件：");
        match user_config_path() {
            Some(path) => println!(
                "  用户配置  {}（{}）",
                path.display(),
                if path.exists() {
                    "已加载"
                } else {
                    "不存在"
                }
            ),
            None => println!("  用户配置  未设置 HOME / XDG_CONFIG_HOME"),
        }
        let project = project_config_path(cwd);
        println!(
            "  项目配置  {}（{}）",
            project.display(),
            if project.exists() {
                "已加载"
            } else {
                "不存在"
            }
        );
    }

    if !loaded.files.is_empty() {
        println!();
        println!("已加载的配置文件：");
        for file in &loaded.files {
            println!("  {}", file.display());
        }
    }
    println!();
    println!(
        "提示：直接编辑配置文件，或用 --pm <语言>=<包管理器> 临时覆盖；--init-config 可生成用户配置。"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "project-init-tool-config-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn defaults_are_modern() {
        let settings = Settings::default();
        assert_eq!(settings.python, PythonPm::Uv);
        assert_eq!(settings.java, JavaPm::Gradle);
        assert_eq!(settings.javascript, JsPm::Pnpm);
    }

    #[test]
    fn parses_partial_config_file() {
        let dir = temp_dir("partial");
        let path = dir.join("config.toml");
        fs::write(&path, "[package_managers]\njava = \"maven\"\n").unwrap();

        let loaded = load(Some(&path), &dir, false, &[]).unwrap();
        assert_eq!(loaded.settings.java, JavaPm::Maven);
        assert_eq!(loaded.settings.python, PythonPm::Uv);
        assert!(matches!(loaded.origins.java, Origin::File(_)));
        assert_eq!(loaded.origins.python, Origin::Default);
    }

    #[test]
    fn rejects_unknown_fields() {
        let dir = temp_dir("unknown-field");
        let path = dir.join("config.toml");
        fs::write(&path, "[package_managers]\nruby = \"bundler\"\n").unwrap();
        let err = load(Some(&path), &dir, false, &[]).unwrap_err().to_string();
        assert!(err.contains("格式错误"), "{err}");
    }

    #[test]
    fn rejects_invalid_enum_value() {
        let dir = temp_dir("bad-value");
        let path = dir.join("config.toml");
        fs::write(&path, "[package_managers]\njava = \"ant\"\n").unwrap();
        let err = load(Some(&path), &dir, false, &[]).unwrap_err().to_string();
        assert!(
            err.contains("unknown variant") || err.contains("格式错误"),
            "{err}"
        );
    }

    #[test]
    fn missing_explicit_config_is_an_error() {
        let dir = temp_dir("missing");
        let err = load(Some(&dir.join("nope.toml")), &dir, false, &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("无法读取配置文件"), "{err}");
    }

    #[test]
    fn no_config_ignores_explicit_file() {
        let dir = temp_dir("no-config");
        let path = dir.join("config.toml");
        fs::write(&path, "[package_managers]\njava = \"maven\"\n").unwrap();
        let loaded = load(Some(&path), &dir, true, &[]).unwrap();
        assert_eq!(loaded.settings.java, JavaPm::Gradle);
        assert!(loaded.files.is_empty());
    }

    #[test]
    fn parses_override_specs() {
        let specs = vec![
            "python=poetry".to_string(),
            "java=maven".to_string(),
            "js=npm".to_string(),
        ];
        let overrides = parse_overrides(&specs).unwrap();
        assert_eq!(overrides.len(), 3);

        let loaded = load(None, &temp_dir("override"), true, &overrides).unwrap();
        assert_eq!(loaded.settings.python, PythonPm::Poetry);
        assert_eq!(loaded.settings.java, JavaPm::Maven);
        assert_eq!(loaded.settings.javascript, JsPm::Npm);
        assert_eq!(loaded.origins.python, Origin::Cli);
    }

    #[test]
    fn rejects_bad_override_specs() {
        for spec in ["python", "python=", "rust=cargo", "java=cargo", "js=deno"] {
            assert!(
                parse_overrides(&[spec.to_string()]).is_err(),
                "{spec} 应当报错"
            );
        }
    }

    #[test]
    fn script_command_prefixes() {
        assert_eq!(JsPm::Pnpm.run("build"), "pnpm build");
        assert_eq!(JsPm::Npm.run("build"), "npm run build");
        assert_eq!(JsPm::Npm.run("start"), "npm start");
        assert_eq!(JsPm::Yarn.run("build"), "yarn build");
        assert_eq!(JsPm::Bun.run("build"), "bun run build");
        assert_eq!(JsPm::Pnpm.install(), "pnpm install");
    }
}
