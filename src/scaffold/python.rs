//! Python 脚手架：调用 `uv init`。

use crate::exec::Command;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Python;

impl Scaffolder for Python {
    fn language(&self) -> Language {
        Language::Python
    }

    fn commands(&self, ctx: &ProjectCtx) -> Vec<Command> {
        vec![
            Command::new(
                "uv",
                [
                    "init",
                    "--name",
                    ctx.snake().as_str(),
                    "--vcs",
                    "none",
                    "--no-readme",
                    ".",
                ],
            )
            .skip_if("pyproject.toml"),
        ]
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &[
            "__pycache__/",
            "*.py[cod]",
            ".venv/",
            "dist/",
            "*.egg-info/",
        ]
    }

    fn next_steps(&self, ctx: &ProjectCtx) -> Vec<String> {
        vec!["uv sync".to_string(), format!("uv run {}", ctx.kebab())]
    }
}
