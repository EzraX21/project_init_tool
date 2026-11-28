//! Python 脚手架：uv 调用官方 `uv init`，Poetry / PDM 使用内置模板。

use crate::config::PythonPm;
use crate::exec::{Command, GeneratedFile};
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Python {
    pm: PythonPm,
}

impl Python {
    pub fn new(pm: PythonPm) -> Self {
        Self { pm }
    }
}

const PYPROJECT_POETRY: &str = r#"[tool.poetry]
name = "__NAME__"
version = "0.1.0"
description = "__NAME__ project"
package-mode = false

[tool.poetry.dependencies]
python = ">=3.11"

[build-system]
requires = ["poetry-core>=2.0.0"]
build-backend = "poetry.core.masonry.api"
"#;

const PYPROJECT_PDM: &str = r#"[project]
name = "__NAME__"
version = "0.1.0"
description = "__NAME__ project"
requires-python = ">=3.11"
dependencies = []

[tool.pdm]
distribution = false
"#;

const MAIN_PY: &str = r#"def main() -> None:
    print("Hello from __NAME__!")


if __name__ == "__main__":
    main()
"#;

impl Scaffolder for Python {
    fn language(&self) -> Language {
        Language::Python
    }

    fn package_manager(&self) -> Option<&'static str> {
        Some(self.pm.label())
    }

    fn commands(&self, ctx: &ProjectCtx) -> Vec<Command> {
        match self.pm {
            PythonPm::Uv => vec![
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
            ],
            PythonPm::Poetry | PythonPm::Pdm => Vec::new(),
        }
    }

    fn files(&self, ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        let name = ctx.kebab();
        match self.pm {
            PythonPm::Uv => Vec::new(),
            PythonPm::Poetry => vec![
                GeneratedFile::new(
                    "pyproject.toml",
                    PYPROJECT_POETRY.replace("__NAME__", &name),
                ),
                GeneratedFile::new("main.py", MAIN_PY.replace("__NAME__", &name)),
            ],
            PythonPm::Pdm => vec![
                GeneratedFile::new("pyproject.toml", PYPROJECT_PDM.replace("__NAME__", &name)),
                GeneratedFile::new("main.py", MAIN_PY.replace("__NAME__", &name)),
            ],
        }
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &[
            "__pycache__/",
            "*.py[cod]",
            ".venv/",
            "dist/",
            "*.egg-info/",
            ".pdm-build/",
        ]
    }

    fn next_steps(&self, ctx: &ProjectCtx) -> Vec<String> {
        match self.pm {
            PythonPm::Uv => vec!["uv sync".to_string(), format!("uv run {}", ctx.kebab())],
            PythonPm::Poetry => vec![
                "poetry install".to_string(),
                "poetry run python main.py".to_string(),
            ],
            PythonPm::Pdm => vec![
                "pdm install".to_string(),
                "pdm run python main.py".to_string(),
            ],
        }
    }
}
