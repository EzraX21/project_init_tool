//! project-init-tool：交互式多语言项目脚手架。

mod cli;
mod config;
mod exec;
mod lang;
mod name;
mod prompt;
mod scaffold;

use std::fs;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result, anyhow, bail};

use clap::Parser;

use crate::cli::Args;
use crate::exec::Executor;
use crate::lang::Language;
use crate::scaffold::{Plan, ProjectCtx, Report};

/// 命令行入口，`project-init-tool` 与 `pit` 共用。
pub fn run_cli() -> ExitCode {
    reset_sigpipe();
    match run() {
        Ok(code) => code,
        Err(err) => {
            if err.downcast_ref::<prompt::Canceled>().is_some() {
                eprintln!("已取消。");
                return ExitCode::from(130);
            }
            eprintln!("错误：{err:#}");
            ExitCode::FAILURE
        }
    }
}

/// 恢复 SIGPIPE 的默认行为。
///
/// Rust 默认忽略 SIGPIPE，导致 `--help | head` 这类管道被下游关闭时
/// `println!` 触发 broken pipe panic；恢复默认处理后进程会安静退出。
#[cfg(unix)]
fn reset_sigpipe() {
    // SAFETY: 只在启动时把 SIGPIPE 恢复为系统默认处理，不涉及内存。
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn reset_sigpipe() {}

fn run() -> Result<ExitCode> {
    let args = Args::parse();

    if args.list_langs {
        print_languages();
        return Ok(ExitCode::SUCCESS);
    }

    if args.init_config {
        let path = config::init_user_config(args.force)?;
        println!("已写入默认配置：{}", path.display());
        return Ok(ExitCode::SUCCESS);
    }

    let cwd = std::env::current_dir().context("无法读取当前工作目录")?;
    let overrides = config::parse_overrides(&args.pm)?;
    let loaded = config::load(args.config.as_deref(), &cwd, args.no_config, &overrides)?;

    if args.show_config {
        config::print_report(&loaded, &cwd);
        return Ok(ExitCode::SUCCESS);
    }

    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();

    let name = resolve_name(&args, interactive)?;
    let languages = resolve_languages(&args, interactive)?;

    let base = match &args.dir {
        Some(dir) if dir.is_absolute() => dir.clone(),
        Some(dir) => cwd.join(dir),
        None => cwd.clone(),
    };
    let root = base.join(&name);

    check_target(&args, &root, interactive)?;

    let ctx = ProjectCtx::new(name, root);
    let plan = scaffold::build_plan(&ctx, &languages, args.git, &loaded.settings);

    print_plan(&ctx, &plan, args.dry_run);

    if args.dry_run {
        return Ok(ExitCode::SUCCESS);
    }

    if !args.yes && interactive && !prompt::confirm("确认创建？", true)? {
        println!("已取消。");
        return Ok(ExitCode::SUCCESS);
    }

    fs::create_dir_all(&ctx.root)
        .with_context(|| format!("无法创建目录 {}", ctx.root.display()))?;

    let executor = Executor::new(false, args.verbose);
    let report = scaffold::execute(&ctx, &plan, &executor)?;

    print_summary(&ctx, &plan, &report);
    Ok(if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn resolve_name(args: &Args, interactive: bool) -> Result<String> {
    let name = match args.name.clone() {
        Some(name) => name,
        None if interactive => prompt::ask_name()?,
        None => bail!("非交互模式下请用 --name 指定项目名称"),
    };
    let name = name.trim().to_string();
    name::validate(&name).map_err(|msg| anyhow!("项目名称无效：{msg}"))?;
    Ok(name)
}

fn resolve_languages(args: &Args, interactive: bool) -> Result<Vec<Language>> {
    let mut languages = args.lang.clone();
    if languages.is_empty() {
        if !interactive {
            bail!(
                "非交互模式下请用 --lang 指定技术栈，可选：{}",
                Language::ids().join(", ")
            );
        }
        languages = prompt::ask_languages()?;
    }

    let mut unique = Vec::with_capacity(languages.len());
    for language in languages {
        if !unique.contains(&language) {
            unique.push(language);
        }
    }

    if unique.contains(&Language::JavaScript) && unique.contains(&Language::TypeScript) {
        bail!("JavaScript 与 TypeScript 只能选择其一（TypeScript 已覆盖 JavaScript）");
    }

    Ok(unique)
}

enum Target {
    Missing,
    EmptyDir,
    NonEmptyDir,
    NotADir,
}

fn inspect_target(root: &Path) -> Result<Target> {
    match fs::metadata(root) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Target::Missing),
        Err(err) => Err(err).with_context(|| format!("无法访问 {}", root.display())),
        Ok(meta) if !meta.is_dir() => Ok(Target::NotADir),
        Ok(_) => {
            let mut entries =
                fs::read_dir(root).with_context(|| format!("无法读取目录 {}", root.display()))?;
            Ok(match entries.next() {
                Some(entry) => {
                    entry.with_context(|| format!("无法读取目录 {}", root.display()))?;
                    Target::NonEmptyDir
                }
                None => Target::EmptyDir,
            })
        }
    }
}

fn check_target(args: &Args, root: &Path, interactive: bool) -> Result<()> {
    match inspect_target(root)? {
        Target::NotADir => bail!("{} 已存在且不是目录", root.display()),
        Target::NonEmptyDir if !args.force && !args.dry_run => {
            if interactive && !args.yes {
                if !prompt::confirm(
                    &format!("目录 {} 已存在且非空，是否继续？", root.display()),
                    false,
                )? {
                    return Err(prompt::Canceled.into());
                }
            } else {
                bail!("目录 {} 已存在且非空；使用 --force 继续", root.display());
            }
            Ok(())
        }
        Target::NonEmptyDir => {
            println!("提示：目标目录非空，已存在的文件会被跳过。");
            Ok(())
        }
        _ => Ok(()),
    }
}

fn print_plan(ctx: &ProjectCtx, plan: &Plan, dry_run: bool) {
    println!();
    println!("项目名称：{}", ctx.name);
    println!("目标目录：{}", ctx.root.display());
    let labels: Vec<&str> = plan.langs.iter().map(|p| p.language.label()).collect();
    println!(
        "技术栈：{}",
        if labels.is_empty() {
            "（未选择）".to_string()
        } else {
            labels.join("、")
        }
    );
    println!();
    println!(
        "创建计划（{} 个文件，{} 条命令）：",
        plan.file_count(),
        plan.command_count()
    );

    if plan.langs.is_empty() {
        println!("  （未选择技术栈，仅创建基础文件）");
    }
    for lang_plan in &plan.langs {
        let title = match lang_plan.package_manager {
            Some(package_manager) => {
                format!("{} · {}", lang_plan.language.label(), package_manager)
            }
            None => lang_plan.language.label().to_string(),
        };
        println!("  [{title}]");
        for command in &lang_plan.commands {
            println!("      → {}", command.display());
        }
        for file in &lang_plan.files {
            println!("      + {}", file.path.display());
        }
    }
    println!("  [基础文件]");
    println!("      + README.md");
    println!("      ~ .gitignore");

    if !plan.global_commands.is_empty() {
        println!("  [Git]");
        for command in &plan.global_commands {
            println!("      → {}", command.display());
        }
    }

    if dry_run {
        println!();
        println!("（dry-run：以上操作均未执行）");
    }
}

fn print_summary(ctx: &ProjectCtx, plan: &Plan, report: &Report) {
    println!();
    if report.ok() {
        println!("✔ 创建完成：{}", ctx.root.display());
        println!(
            "  写入 {} 个文件，执行 {} 条命令",
            report.total_files(),
            report.total_commands()
        );
    } else {
        let failed: Vec<_> = report.failures().collect();
        println!("✘ 创建完成，但有 {} 个步骤失败：", failed.len());
        for step in failed {
            println!("  - {}（{} 个错误）", step.label, step.errors.len());
        }
        println!("  详细错误见上方 ✘ 标记。");
    }

    let steps: Vec<&String> = plan
        .langs
        .iter()
        .flat_map(|lang_plan| lang_plan.next_steps.iter())
        .collect();
    if !steps.is_empty() {
        println!();
        println!("后续步骤：");
        println!("  cd {}", shell_quote(&ctx.root.display().to_string()));
        for step in steps {
            println!("  {step}");
        }
    }
}

fn print_languages() {
    println!("支持的技术栈：");
    for language in Language::ALL {
        println!(
            "  {:<8} {:<12} 需要 {}",
            language.id(),
            language.label(),
            language.requirement()
        );
    }
    println!();
    println!("--lang 可重复或用逗号分隔，例如：-l rust,go");
    println!("内置默认包管理器：python=uv、java=gradle、javascript=pnpm");
    println!("用 --show-config 查看当前生效配置，--pm 临时覆盖。");
}

fn shell_quote(value: &str) -> String {
    let needs_quote = value.is_empty()
        || value
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '\'' | '"' | '$' | '`'));
    if needs_quote {
        format!("'{}'", value.replace('\'', "'\\''"))
    } else {
        value.to_string()
    }
}
