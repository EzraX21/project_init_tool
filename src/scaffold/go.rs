//! Go 脚手架：`go mod init` + 一个可运行的 `main.go`。

use crate::exec::{Command, GeneratedFile};
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Go;

const MAIN_GO: &str = r#"package main

import "fmt"

func main() {
	fmt.Println("Hello from __NAME__!")
}
"#;

impl Scaffolder for Go {
    fn language(&self) -> Language {
        Language::Go
    }

    fn commands(&self, ctx: &ProjectCtx) -> Vec<Command> {
        vec![Command::new("go", ["mod", "init", ctx.snake().as_str()]).skip_if("go.mod")]
    }

    fn files(&self, ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        vec![GeneratedFile::new(
            "main.go",
            MAIN_GO.replace("__NAME__", &ctx.snake()),
        )]
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &["*.test", "*.out", "/bin/"]
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        vec!["go run .".to_string()]
    }
}
