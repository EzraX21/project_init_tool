//! Rust 脚手架：调用 `cargo init`。

use crate::exec::Command;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Rust;

impl Scaffolder for Rust {
    fn language(&self) -> Language {
        Language::Rust
    }

    fn commands(&self, ctx: &ProjectCtx) -> Vec<Command> {
        vec![
            Command::new(
                "cargo",
                ["init", "--name", ctx.snake().as_str(), "--vcs", "none", "."],
            )
            .skip_if("Cargo.toml"),
        ]
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &["/target/"]
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        vec!["cargo run".to_string()]
    }
}
