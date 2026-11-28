//! JavaScript / TypeScript 脚手架：内置 ESM 模板，包管理器只影响安装与运行命令。

use crate::config::JsPm;
use crate::exec::GeneratedFile;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct JavaScript {
    typescript: bool,
    pm: JsPm,
}

impl JavaScript {
    pub fn new(typescript: bool, pm: JsPm) -> Self {
        Self { typescript, pm }
    }
}

const PACKAGE_JS: &str = r#"{
  "name": "__NAME__",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "description": "__NAME__ project",
  "scripts": {
    "start": "node src/index.js"
  },
  "engines": {
    "node": ">=20"
  }
}
"#;

const PACKAGE_TS: &str = r#"{
  "name": "__NAME__",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "description": "__NAME__ project",
  "main": "dist/index.js",
  "scripts": {
    "build": "tsc",
    "start": "node dist/index.js",
    "dev": "tsc --watch"
  },
  "devDependencies": {
    "typescript": "^5.7.2"
  },
  "engines": {
    "node": ">=20"
  }
}
"#;

const TSCONFIG: &str = r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "rootDir": "src",
    "outDir": "dist",
    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "sourceMap": true,
    "declaration": true
  },
  "include": ["src"]
}
"#;

const INDEX_JS: &str = r#"const greeting = "Hello from __DISPLAY__!";

console.log(greeting);
"#;

const INDEX_TS: &str = r#"function greet(name: string): string {
  return `Hello from ${name}!`;
}

console.log(greet("__DISPLAY__"));
"#;

impl Scaffolder for JavaScript {
    fn language(&self) -> Language {
        if self.typescript {
            Language::TypeScript
        } else {
            Language::JavaScript
        }
    }

    fn package_manager(&self) -> Option<&'static str> {
        Some(self.pm.id())
    }

    fn files(&self, ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        let package_name = ctx.kebab();
        if self.typescript {
            vec![
                GeneratedFile::new(
                    "package.json",
                    PACKAGE_TS.replace("__NAME__", &package_name),
                ),
                GeneratedFile::new("tsconfig.json", TSCONFIG),
                GeneratedFile::new("src/index.ts", INDEX_TS.replace("__DISPLAY__", &ctx.name)),
            ]
        } else {
            vec![
                GeneratedFile::new(
                    "package.json",
                    PACKAGE_JS.replace("__NAME__", &package_name),
                ),
                GeneratedFile::new("src/index.js", INDEX_JS.replace("__DISPLAY__", &ctx.name)),
            ]
        }
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &["node_modules/", "dist/", ".env", "*.tsbuildinfo"]
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        if self.typescript {
            vec![
                self.pm.install(),
                self.pm.run("build"),
                self.pm.run("start"),
            ]
        } else {
            vec![self.pm.run("start")]
        }
    }
}
