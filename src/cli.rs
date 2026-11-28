//! 命令行参数定义。

use std::path::PathBuf;

use clap::Parser;

use crate::lang::Language;

const AFTER_HELP: &str = "\
示例:
  project-init-tool                                 交互式创建
  project-init-tool -n my_app -l rust,go            非交互式创建
  project-init-tool -n web -l ts --dir ~/Projects   指定父目录
  project-init-tool -n demo -l python --dry-run     只看计划，不落盘
  project-init-tool -n api -l java --pm java=maven  临时换用 Maven

技术栈标识符: python, rust, go, java, js, ts, csharp
包管理器: 默认 python=uv、java=gradle、javascript=pnpm
         可用 --pm 覆盖，或编辑 ~/.config/project-init-tool/config.toml 与 ./project-init.toml";

/// 交互式多语言项目脚手架工具。
#[derive(Debug, Parser)]
#[command(
    name = "project-init-tool",
    version,
    about = "交互式多语言项目脚手架工具",
    after_help = AFTER_HELP,
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct Args {
    /// 项目名称（非交互模式下必填）
    #[arg(short, long, value_name = "NAME")]
    pub name: Option<String>,

    /// 技术栈，可重复指定或用逗号分隔
    #[arg(short = 'l', long = "lang", value_name = "LANG", value_delimiter = ',')]
    pub lang: Vec<Language>,

    /// 在指定父目录下创建项目，默认当前目录
    #[arg(short, long, value_name = "DIR")]
    pub dir: Option<PathBuf>,

    /// 跳过确认，直接执行
    #[arg(short, long)]
    pub yes: bool,

    /// 目标目录已存在且非空时仍然继续
    #[arg(long)]
    pub force: bool,

    /// 只打印计划，不写文件、不执行命令
    #[arg(long)]
    pub dry_run: bool,

    /// 初始化 git 仓库
    #[arg(long)]
    pub git: bool,

    /// 显示命令的完整输出
    #[arg(long)]
    pub verbose: bool,

    /// 列出支持的技术栈后退出
    #[arg(long)]
    pub list_langs: bool,

    /// 覆盖包管理器，如 python=poetry、java=maven、js=npm；可重复或用逗号分隔
    #[arg(long = "pm", value_name = "LANG=PM", value_delimiter = ',')]
    pub pm: Vec<String>,

    /// 使用指定的配置文件（不再读取默认位置）
    #[arg(long, value_name = "FILE", conflicts_with = "no_config")]
    pub config: Option<PathBuf>,

    /// 忽略所有配置文件，只使用内置默认值和 --pm
    #[arg(long)]
    pub no_config: bool,

    /// 将默认配置写入用户配置目录后退出（已有文件需配合 --force）
    #[arg(long)]
    pub init_config: bool,

    /// 显示生效的包管理器与配置文件后退出
    #[arg(long)]
    pub show_config: bool,

    /// 打印帮助
    #[arg(short = 'h', long = "help", action = clap::ArgAction::Help)]
    #[allow(dead_code)]
    pub help: Option<bool>,

    /// 打印版本
    #[arg(short = 'V', long = "version", action = clap::ArgAction::Version)]
    #[allow(dead_code)]
    pub version: Option<bool>,
}
