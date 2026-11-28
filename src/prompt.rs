//! 交互式问答。

use std::fmt;

use anyhow::{Result, anyhow};
use inquire::error::InquireError;
use inquire::validator::Validation;
use inquire::{Confirm, CustomUserError, MultiSelect, Select, Text};

use crate::lang::Language;
use crate::name;

/// 用户主动取消（Esc / Ctrl+C）。
#[derive(Debug)]
pub struct Canceled;

impl fmt::Display for Canceled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("用户取消操作")
    }
}

impl std::error::Error for Canceled {}

fn convert(err: InquireError) -> anyhow::Error {
    match err {
        InquireError::OperationCanceled | InquireError::OperationInterrupted => Canceled.into(),
        other => anyhow!("交互输入失败：{other}"),
    }
}

/// 询问项目名称，默认 `test`。
pub fn ask_name() -> Result<String> {
    let validator = |input: &str| -> Result<Validation, CustomUserError> {
        Ok(match name::validate(input.trim()) {
            Ok(()) => Validation::Valid,
            Err(msg) => Validation::Invalid(msg.into()),
        })
    };

    let answer = Text::new("请输入您的项目名称：")
        .with_default("test")
        .with_help_message("字母开头，可包含数字和下划线，例如 my_app")
        .with_validator(validator)
        .prompt()
        .map_err(convert)?;

    Ok(answer.trim().to_string())
}

/// 多选技术栈；选中「JavaScript/TypeScript」时继续询问具体语言。
pub fn ask_languages() -> Result<Vec<Language>> {
    let choices = vec![
        Choice::Lang(Language::Python),
        Choice::Lang(Language::Rust),
        Choice::Lang(Language::Go),
        Choice::Lang(Language::Java),
        Choice::JsTs,
        Choice::Lang(Language::CSharp),
    ];

    let picked = MultiSelect::new("项目技术栈（空格选择，回车确认）：", choices)
        .with_help_message("可多选；JavaScript/TypeScript 会再确认具体语言")
        .prompt()
        .map_err(convert)?;

    let mut languages = Vec::with_capacity(picked.len());
    for choice in picked {
        match choice {
            Choice::Lang(language) => languages.push(language),
            Choice::JsTs => {
                let flavor = Select::new(
                    "请选择 JavaScript 还是 TypeScript：",
                    vec![Language::JavaScript, Language::TypeScript],
                )
                .prompt()
                .map_err(convert)?;
                languages.push(flavor);
            }
        }
    }

    Ok(languages)
}

/// 是/否确认。
pub fn confirm(message: &str, default: bool) -> Result<bool> {
    Confirm::new(message)
        .with_default(default)
        .prompt()
        .map_err(convert)
}

#[derive(Clone)]
enum Choice {
    Lang(Language),
    JsTs,
}

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Choice::Lang(language) => f.write_str(language.label()),
            Choice::JsTs => f.write_str("JavaScript/TypeScript"),
        }
    }
}
