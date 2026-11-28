//! 支持的技术栈定义。

use std::fmt;

use clap::ValueEnum;

/// 支持的技术栈。
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, ValueEnum)]
pub enum Language {
    #[value(name = "python", alias = "py")]
    Python,
    #[value(name = "rust", alias = "rs")]
    Rust,
    #[value(name = "go", alias = "golang")]
    Go,
    #[value(name = "java")]
    Java,
    #[value(name = "js", alias = "javascript", alias = "node")]
    JavaScript,
    #[value(name = "ts", alias = "typescript")]
    TypeScript,
    #[value(name = "csharp", alias = "c#", alias = "cs", alias = "dotnet")]
    CSharp,
}

impl Language {
    /// 所有技术栈，顺序即交互菜单顺序。
    pub const ALL: [Language; 7] = [
        Language::Python,
        Language::Rust,
        Language::Go,
        Language::Java,
        Language::JavaScript,
        Language::TypeScript,
        Language::CSharp,
    ];

    /// `--lang` 可用的标识符。
    pub fn ids() -> Vec<&'static str> {
        Language::ALL.iter().map(|lang| lang.id()).collect()
    }

    /// 命令行标识符。
    pub fn id(self) -> &'static str {
        match self {
            Language::Python => "python",
            Language::Rust => "rust",
            Language::Go => "go",
            Language::Java => "java",
            Language::JavaScript => "js",
            Language::TypeScript => "ts",
            Language::CSharp => "csharp",
        }
    }

    /// 界面显示名称。
    pub fn label(self) -> &'static str {
        match self {
            Language::Python => "Python",
            Language::Rust => "Rust",
            Language::Go => "Go",
            Language::Java => "Java",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::CSharp => "C#",
        }
    }

    /// 构建项目所需环境的展示文本。
    pub fn requirement(self) -> &'static str {
        match self {
            Language::Python => "uv",
            Language::Rust => "Rust 工具链 (cargo)",
            Language::Go => "Go",
            Language::Java => "Gradle 8+ / JDK 17+",
            Language::JavaScript => "Node.js 20+",
            Language::TypeScript => "Node.js 20+ / TypeScript",
            Language::CSharp => ".NET SDK",
        }
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique() {
        let mut ids = Language::ids();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Language::ALL.len());
    }

    #[test]
    fn labels_are_distinct() {
        for (i, a) in Language::ALL.iter().enumerate() {
            for b in &Language::ALL[i + 1..] {
                assert_ne!(a.label(), b.label());
            }
        }
    }
}
