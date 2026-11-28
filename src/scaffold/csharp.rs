//! C# 脚手架：调用 `dotnet new console`。

use crate::exec::Command;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct CSharp;

impl Scaffolder for CSharp {
    fn language(&self) -> Language {
        Language::CSharp
    }

    fn commands(&self, ctx: &ProjectCtx) -> Vec<Command> {
        let project = ctx.pascal();
        vec![
            Command::new(
                "dotnet",
                [
                    "new",
                    "console",
                    "--name",
                    project.as_str(),
                    "--output",
                    ".",
                ],
            )
            .skip_if(format!("{project}.csproj")),
        ]
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &["bin/", "obj/", "*.user"]
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        vec!["dotnet run".to_string()]
    }
}
