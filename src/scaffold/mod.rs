//! 脚手架计划构建与执行。

mod csharp;
mod go;
mod java;
mod javascript;
mod python;
mod rust;

use std::collections::HashSet;
use std::fs;

use anyhow::Result;

use crate::config::Settings;
use crate::exec::{Command, Executor, GeneratedFile, Outcome};
use crate::lang::Language;
use crate::name;

/// 项目上下文：名称与目标根目录。
pub struct ProjectCtx {
    pub name: String,
    pub root: std::path::PathBuf,
}

impl ProjectCtx {
    pub fn new(name: impl Into<String>, root: impl Into<std::path::PathBuf>) -> Self {
        Self {
            name: name.into(),
            root: root.into(),
        }
    }

    /// 小写蛇形，用于 Rust/Go/Python 等标识符。
    pub fn snake(&self) -> String {
        name::snake(&self.name)
    }

    /// 短横线命名，用于 npm 包名与 uv 脚本名。
    pub fn kebab(&self) -> String {
        name::kebab(&self.name)
    }

    /// 大驼峰，用于 C# 项目名与命名空间。
    pub fn pascal(&self) -> String {
        name::pascal(&self.name)
    }

    /// Java 包名。
    pub fn java_package(&self) -> String {
        name::java_package(&self.name)
    }
}

/// 一种技术栈的脚手架。
pub trait Scaffolder {
    fn language(&self) -> Language;

    /// 由内置模板生成的文件。
    fn files(&self, _ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        Vec::new()
    }

    /// 需要调用的官方初始化命令。
    fn commands(&self, _ctx: &ProjectCtx) -> Vec<Command> {
        Vec::new()
    }

    /// 追加到 .gitignore 的条目。
    fn gitignore(&self) -> &'static [&'static str] {
        &[]
    }

    /// 生成 README 中的快速开始命令。
    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        Vec::new()
    }

    /// 使用的包管理器展示名；`None` 表示该语言没有可选项。
    fn package_manager(&self) -> Option<&'static str> {
        None
    }
}

fn scaffolder(language: Language, settings: &Settings) -> Box<dyn Scaffolder> {
    match language {
        Language::Python => Box::new(python::Python::new(settings.python)),
        Language::Rust => Box::new(rust::Rust),
        Language::Go => Box::new(go::Go),
        Language::Java => Box::new(java::Java::new(settings.java)),
        Language::JavaScript => Box::new(javascript::JavaScript::new(false, settings.javascript)),
        Language::TypeScript => Box::new(javascript::JavaScript::new(true, settings.javascript)),
        Language::CSharp => Box::new(csharp::CSharp),
    }
}

/// 单个技术栈的计划。
pub struct LangPlan {
    pub language: Language,
    pub package_manager: Option<&'static str>,
    pub commands: Vec<Command>,
    pub files: Vec<GeneratedFile>,
    pub next_steps: Vec<String>,
}

/// 一次完整创建的计划。
pub struct Plan {
    pub langs: Vec<LangPlan>,
    pub readme: GeneratedFile,
    pub gitignore: GeneratedFile,
    pub global_commands: Vec<Command>,
}

impl Plan {
    pub fn command_count(&self) -> usize {
        self.langs
            .iter()
            .map(|plan| plan.commands.len())
            .sum::<usize>()
            + self.global_commands.len()
    }

    pub fn file_count(&self) -> usize {
        self.langs
            .iter()
            .map(|plan| plan.files.len())
            .sum::<usize>()
            + 2
    }
}

const BASE_GITIGNORE: &[&str] = &[".DS_Store", "Thumbs.db", "*.log"];

/// 根据技术栈构建创建计划（不触碰文件系统）。
pub fn build_plan(
    ctx: &ProjectCtx,
    languages: &[Language],
    with_git: bool,
    settings: &Settings,
) -> Plan {
    let mut lang_plans = Vec::with_capacity(languages.len());
    let mut gitignore: Vec<String> = BASE_GITIGNORE.iter().map(|s| s.to_string()).collect();
    let mut seen: HashSet<String> = gitignore.iter().cloned().collect();

    for &requested in languages {
        let scaffolder = scaffolder(requested, settings);
        let language = scaffolder.language();
        for entry in scaffolder.gitignore() {
            if seen.insert((*entry).to_string()) {
                gitignore.push((*entry).to_string());
            }
        }
        lang_plans.push(LangPlan {
            language,
            package_manager: scaffolder.package_manager(),
            commands: scaffolder.commands(ctx),
            files: scaffolder.files(ctx),
            next_steps: scaffolder.next_steps(ctx),
        });
    }

    let readme = GeneratedFile::new("README.md", render_readme(ctx, &lang_plans));
    let mut desired_gitignore = String::new();
    for entry in &gitignore {
        desired_gitignore.push_str(entry);
        desired_gitignore.push('\n');
    }

    let mut global_commands = Vec::new();
    if with_git {
        global_commands.push(Command::new("git", ["init", "--quiet"]).skip_if(".git"));
    }

    Plan {
        langs: lang_plans,
        readme,
        gitignore: GeneratedFile::overwrite(".gitignore", desired_gitignore),
        global_commands,
    }
}

fn render_readme(ctx: &ProjectCtx, langs: &[LangPlan]) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", ctx.name));
    out.push_str("本项目由 `project-init-tool` 生成。\n\n");

    if langs.is_empty() {
        out.push_str("未选择技术栈，可按需在目录中添加项目文件。\n");
        return out;
    }

    out.push_str("## 技术栈\n\n");
    for plan in langs {
        match plan.package_manager {
            Some(package_manager) => out.push_str(&format!(
                "- {}（{}）\n",
                plan.language.label(),
                package_manager
            )),
            None => out.push_str(&format!("- {}\n", plan.language.label())),
        }
    }
    out.push('\n');

    out.push_str("## 快速开始\n\n");
    for plan in langs {
        out.push_str(&format!("### {}\n\n", plan.language.label()));
        if plan.next_steps.is_empty() {
            out.push_str("请参考该技术栈的官方文档。\n\n");
            continue;
        }
        out.push_str("```bash\n");
        for step in &plan.next_steps {
            out.push_str(step);
            out.push('\n');
        }
        out.push_str("```\n\n");
    }

    out.push_str("## 说明\n\n");
    out.push_str("已存在的文件不会被覆盖；重复运行时可用 `--force` 继续补齐缺失内容。\n");
    out
}

/// 合并已有的 .gitignore 与期望条目，保留原有内容并去重。
pub fn merge_gitignore(existing: &str, desired: &[String]) -> String {
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    let mut seen: HashSet<String> = lines
        .iter()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .map(|line| line.trim().to_string())
        .collect();

    for entry in desired {
        let key = entry.trim().to_string();
        if !key.is_empty() && seen.insert(key) {
            lines.push(entry.clone());
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// 单个步骤（技术栈 / 基础文件 / Git）的执行结果。
pub struct StepResult {
    pub label: String,
    pub files: usize,
    pub commands: usize,
    pub errors: Vec<String>,
}

impl StepResult {
    fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            files: 0,
            commands: 0,
            errors: Vec::new(),
        }
    }

    fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

#[derive(Default)]
pub struct Report {
    pub steps: Vec<StepResult>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.steps.iter().all(StepResult::ok)
    }

    pub fn total_files(&self) -> usize {
        self.steps.iter().map(|step| step.files).sum()
    }

    pub fn total_commands(&self) -> usize {
        self.steps.iter().map(|step| step.commands).sum()
    }

    pub fn failures(&self) -> impl Iterator<Item = &StepResult> {
        self.steps.iter().filter(|step| !step.ok())
    }
}

/// 执行计划；单个技术栈失败不会中断其他技术栈。
pub fn execute(ctx: &ProjectCtx, plan: &Plan, executor: &Executor) -> Result<Report> {
    let mut report = Report::default();
    let total = plan.langs.len();

    for (index, lang_plan) in plan.langs.iter().enumerate() {
        println!("  [{}/{}] {}", index + 1, total, lang_plan.language.label());
        let mut step = StepResult::new(lang_plan.language.label());

        for file in &lang_plan.files {
            match executor.write(&ctx.root, file) {
                Ok(Outcome::Done) => step.files += 1,
                Ok(_) => {}
                Err(err) => step.errors.push(format!("{err:#}")),
            }
        }
        for command in &lang_plan.commands {
            match executor.run(&ctx.root, command) {
                Ok(Outcome::Done) => step.commands += 1,
                Ok(_) => {}
                Err(err) => step.errors.push(format!("{err:#}")),
            }
        }

        print_errors(&step);
        report.steps.push(step);
    }

    println!("  [基础文件]");
    let mut base = StepResult::new("基础文件");
    match executor.write(&ctx.root, &plan.readme) {
        Ok(Outcome::Done) => base.files += 1,
        Ok(_) => {}
        Err(err) => base.errors.push(format!("{err:#}")),
    }

    let gitignore_path = ctx.root.join(&plan.gitignore.path);
    let existing = fs::read_to_string(&gitignore_path).unwrap_or_default();
    let desired: Vec<String> = plan.gitignore.content.lines().map(str::to_string).collect();
    let merged = merge_gitignore(&existing, &desired);
    if merged != existing {
        let file = GeneratedFile::overwrite(plan.gitignore.path.clone(), merged);
        match executor.write(&ctx.root, &file) {
            Ok(Outcome::Done) => base.files += 1,
            Ok(_) => {}
            Err(err) => base.errors.push(format!("{err:#}")),
        }
    }
    print_errors(&base);
    report.steps.push(base);

    if !plan.global_commands.is_empty() {
        println!("  [Git]");
        let mut step = StepResult::new("Git");
        for command in &plan.global_commands {
            match executor.run(&ctx.root, command) {
                Ok(Outcome::Done) => step.commands += 1,
                Ok(_) => {}
                Err(err) => step.errors.push(format!("{err:#}")),
            }
        }
        print_errors(&step);
        report.steps.push(step);
    }

    Ok(report)
}

fn print_errors(step: &StepResult) {
    for error in &step.errors {
        for (index, line) in error.lines().enumerate() {
            if index == 0 {
                println!("      ✘ {line}");
            } else {
                println!("        {line}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{JavaPm, JsPm, PythonPm, Settings};

    fn ctx() -> ProjectCtx {
        ProjectCtx::new("my_app", "/tmp/my_app")
    }

    fn plan(languages: &[Language]) -> Plan {
        build_plan(&ctx(), languages, false, &Settings::default())
    }

    fn plan_with(languages: &[Language], settings: &Settings) -> Plan {
        build_plan(&ctx(), languages, false, settings)
    }

    fn paths(plan: &Plan) -> Vec<String> {
        plan.langs[0]
            .files
            .iter()
            .map(|file| file.path.to_string_lossy().to_string())
            .collect()
    }

    #[test]
    fn plan_for_rust_has_cargo_init_and_no_readme_override() {
        let plan = plan(&[Language::Rust]);
        assert_eq!(plan.langs.len(), 1);
        assert_eq!(plan.langs[0].commands.len(), 1);
        assert!(plan.langs[0].commands[0].display().contains("cargo init"));
        assert_eq!(plan.readme.path, std::path::PathBuf::from("README.md"));
        assert!(plan.gitignore.content.contains("/target/"));
    }

    #[test]
    fn plan_for_java_generates_three_files() {
        let plan = plan(&[Language::Java]);
        let paths = paths(&plan);
        assert!(paths.contains(&"settings.gradle.kts".to_string()));
        assert!(paths.contains(&"build.gradle.kts".to_string()));
        assert!(
            paths
                .iter()
                .any(|path| path.ends_with("src/main/java/my_app/Main.java"))
        );
        assert_eq!(plan.langs[0].package_manager, Some("Gradle"));
    }

    #[test]
    fn java_maven_plan_generates_pom() {
        let settings = Settings {
            java: JavaPm::Maven,
            ..Settings::default()
        };
        let plan = plan_with(&[Language::Java], &settings);
        let paths = paths(&plan);
        assert!(paths.contains(&"pom.xml".to_string()));
        assert!(!paths.contains(&"build.gradle.kts".to_string()));
        let pom = plan.langs[0]
            .files
            .iter()
            .find(|file| file.path == std::path::Path::new("pom.xml"))
            .unwrap();
        assert!(pom.content.contains("<mainClass>my_app.Main</mainClass>"));
        assert!(
            plan.langs[0]
                .next_steps
                .iter()
                .any(|step| step.contains("mvn compile exec:java"))
        );
        assert_eq!(plan.langs[0].package_manager, Some("Maven"));
    }

    #[test]
    fn python_poetry_plan_uses_template_without_uv() {
        let settings = Settings {
            python: PythonPm::Poetry,
            ..Settings::default()
        };
        let plan = plan_with(&[Language::Python], &settings);
        assert!(plan.langs[0].commands.is_empty());
        let paths = paths(&plan);
        assert!(paths.contains(&"pyproject.toml".to_string()));
        assert!(paths.contains(&"main.py".to_string()));
        let pyproject = plan.langs[0]
            .files
            .iter()
            .find(|file| file.path == std::path::Path::new("pyproject.toml"))
            .unwrap();
        assert!(pyproject.content.contains("[tool.poetry]"));
        assert_eq!(plan.langs[0].package_manager, Some("Poetry"));
        assert!(
            plan.langs[0]
                .next_steps
                .iter()
                .any(|step| step == "poetry install")
        );
    }

    #[test]
    fn python_pdm_plan_uses_project_table() {
        let settings = Settings {
            python: PythonPm::Pdm,
            ..Settings::default()
        };
        let plan = plan_with(&[Language::Python], &settings);
        let pyproject = plan.langs[0]
            .files
            .iter()
            .find(|file| file.path == std::path::Path::new("pyproject.toml"))
            .unwrap();
        assert!(pyproject.content.contains("[project]"));
        assert!(pyproject.content.contains("distribution = false"));
        assert_eq!(plan.langs[0].package_manager, Some("PDM"));
    }

    #[test]
    fn plan_for_typescript_includes_tsconfig_and_typescript_dep() {
        let plan = plan(&[Language::TypeScript]);
        let names = paths(&plan);
        assert!(names.contains(&"tsconfig.json".to_string()));
        let package = plan.langs[0]
            .files
            .iter()
            .find(|file| file.path == std::path::Path::new("package.json"))
            .unwrap();
        assert!(package.content.contains("typescript"));
    }

    #[test]
    fn typescript_uses_selected_package_manager_commands() {
        let settings = Settings {
            javascript: JsPm::Npm,
            ..Settings::default()
        };
        let plan = plan_with(&[Language::TypeScript], &settings);
        assert_eq!(plan.langs[0].package_manager, Some("npm"));
        assert_eq!(
            plan.langs[0].next_steps,
            vec!["npm install", "npm run build", "npm start"]
        );
    }

    #[test]
    fn javascript_default_step_uses_pnpm() {
        let plan = plan(&[Language::JavaScript]);
        assert_eq!(plan.langs[0].next_steps, vec!["pnpm start"]);
    }

    #[test]
    fn readme_lists_package_manager() {
        let settings = Settings {
            python: PythonPm::Poetry,
            ..Settings::default()
        };
        let plan = plan_with(&[Language::Python], &settings);
        assert!(plan.readme.content.contains("Python（Poetry）"));
    }

    #[test]
    fn plan_deduplicates_gitignore_entries() {
        let plan = plan(&[Language::JavaScript, Language::TypeScript]);
        let count = plan
            .gitignore
            .content
            .lines()
            .filter(|line| *line == "node_modules/")
            .count();
        assert_eq!(count, 1);
    }

    #[test]
    fn plan_includes_git_init_when_requested() {
        let plan = build_plan(&ctx(), &[Language::Go], true, &Settings::default());
        assert_eq!(plan.global_commands.len(), 1);
        assert!(plan.global_commands[0].display().contains("git init"));
    }

    #[test]
    fn merge_gitignore_keeps_existing_lines() {
        let existing = "# custom\nfoo\n";
        let desired = vec!["foo".to_string(), "bar".to_string()];
        let merged = merge_gitignore(existing, &desired);
        assert_eq!(merged, "# custom\nfoo\nbar\n");
    }

    #[test]
    fn merge_gitignore_handles_empty_file() {
        let merged = merge_gitignore("", &["a".to_string()]);
        assert_eq!(merged, "a\n");
    }
}
