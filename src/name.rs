//! 项目名称校验与标识符派生。
//!
//! 名称规则与旧版 Python 实现保持一致：
//! 字母开头，中间允许字母/数字/单下划线，字母或数字结尾。

/// 校验项目名称。
///
/// 规则：`^[A-Za-z][A-Za-z0-9]*(?:_[A-Za-z0-9]+)*$`
pub fn validate(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("名称不能为空".to_string());
    }
    if name.chars().count() > 64 {
        return Err("名称不能超过 64 个字符".to_string());
    }
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return Err("名称必须以英文字母开头".to_string());
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("名称只能包含英文字母、数字和下划线".to_string());
    }
    if name.ends_with('_') {
        return Err("名称不能以下划线结尾".to_string());
    }
    if name.contains("__") {
        return Err("名称中不能出现连续的下划线".to_string());
    }
    Ok(())
}

/// 转为小写蛇形命名：`MyApp` -> `myapp`，`my_app` -> `my_app`。
pub fn snake(name: &str) -> String {
    name.to_ascii_lowercase()
}

/// 转为短横线命名，用于 npm 包名等：`my_app` -> `my-app`。
pub fn kebab(name: &str) -> String {
    snake(name).replace('_', "-")
}

/// 转为大驼峰命名：`my_app` -> `MyApp`。
pub fn pascal(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for part in name.split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// Java 包名：转小写；如果是 Java 关键字则追加下划线避免语法错误。
pub fn java_package(name: &str) -> String {
    let pkg = snake(name);
    if JAVA_KEYWORDS.contains(&pkg.as_str()) {
        format!("{pkg}_")
    } else {
        pkg
    }
}

const JAVA_KEYWORDS: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "package",
    "private",
    "protected",
    "public",
    "record",
    "return",
    "sealed",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "try",
    "var",
    "void",
    "volatile",
    "while",
    "yield",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_names() {
        for name in ["test", "my_app", "MyApp", "a1", "a_1b", "app_2024"] {
            assert!(validate(name).is_ok(), "{name} 应当合法");
        }
    }

    #[test]
    fn rejects_invalid_names() {
        for name in [
            "", "1abc", "_abc", "abc_", "a__b", "a-b", "a b", "中文", "a.b", "a+",
        ] {
            assert!(validate(name).is_err(), "{name} 应当非法");
        }
    }

    #[test]
    fn derives_identifiers() {
        assert_eq!(snake("MyApp"), "myapp");
        assert_eq!(kebab("my_app"), "my-app");
        assert_eq!(pascal("my_app"), "MyApp");
        assert_eq!(pascal("test"), "Test");
        assert_eq!(java_package("Class"), "class_");
        assert_eq!(java_package("my_app"), "my_app");
    }
}
