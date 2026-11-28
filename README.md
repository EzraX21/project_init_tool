# project-init-tool

交互式多语言项目脚手架工具。用 Rust 重写了原先的 Python 版本，支持一次选择多种技术栈，在同一个项目目录里生成对应的骨架。

```text
$ project-init-tool
? 请输入您的项目名称： my_app
? 项目技术栈（空格选择，回车确认）： Rust、Go
...
✔ 创建完成：/home/you/my_app
```

## 功能

- **交互式创建**：项目名称、技术栈多选、创建前确认，全部中文提示。
- **非交互式创建**：`-n` / `-l` / `--dir` / `--yes`，适合脚本和 CI。
- **官方工具优先**：Python 调用 `uv init`，Rust 调用 `cargo init`，Go 调用 `go mod init`，C# 调用 `dotnet new console`；Java / JavaScript / TypeScript 使用内置模板。
- **失败可恢复**：某个技术栈初始化失败（例如没装工具链）不会中断其他技术栈，结束时汇总并以非 0 退出。
- **不破坏已有内容**：目标目录非空时默认拒绝；`--force` 继续，但已存在的文件一律跳过，`.gitignore` 采用合并而不是覆盖。
- **预演**：`--dry-run` 只打印计划，不写文件、不执行命令。
- **可选 Git**：`--git` 在生成完成后 `git init`。

## 安装

```bash
# 直接安装到 ~/.cargo/bin
cargo install --path .

# 或者构建后使用 target/release/project-init-tool
cargo build --release
```

## 使用

### 交互式

```bash
project-init-tool
```

流程：

1. 输入项目名称（默认 `test`，按回车接受默认值）。
2. 用空格勾选技术栈，回车确认；勾选「JavaScript/TypeScript」后会再询问具体是 JS 还是 TS。
3. 查看创建计划，确认后执行。

按 `Esc` 或 `Ctrl+C` 取消，退出码为 `130`。

### 非交互式

```bash
# 在 ./my_app 下同时生成 Rust 和 Go 项目
project-init-tool -n my_app -l rust,go --yes

# 在指定父目录下创建
project-init-tool -n web -l ts --dir ~/Projects --yes

# 只看计划
project-init-tool -n demo -l python --dry-run

# 目标目录已存在且非空时继续，补齐缺少的文件
project-init-tool -n demo -l java --force
```

`-l` 可以重复，也可以用逗号分隔：

```bash
project-init-tool -n app -l rust -l java -l java   # 重复项自动去重
```

## 支持的技术栈

| 技术栈 | 生成方式 | 需要 | 主要产物 |
| --- | --- | --- | --- |
| Python | `uv init --name <name> --vcs none --no-readme .` | [uv](https://docs.astral.sh/uv/) | `pyproject.toml`、`.python-version`、`src/<module>/__init__.py` |
| Rust | `cargo init --name <name> --vcs none .` | Rust 工具链 | `Cargo.toml`、`src/main.rs` |
| Go | `go mod init <name>` + 内置 `main.go` | Go | `go.mod`、`main.go` |
| Java | 内置 Gradle（Kotlin DSL）模板 | Gradle 8+、JDK 17+ | `settings.gradle.kts`、`build.gradle.kts`、`src/main/java/<pkg>/Main.java` |
| JavaScript | 内置 ESM 模板 | Node.js 20+ | `package.json`、`src/index.js` |
| TypeScript | 内置 ESM + tsc 模板 | Node.js 20+ | `package.json`、`tsconfig.json`、`src/index.ts` |
| C# | `dotnet new console --name <PascalName> --output .` | .NET SDK | `<PascalName>.csproj`、`Program.cs` |

无论选择哪些技术栈，还会生成：

- `README.md`：项目说明 + 各技术栈的快速开始命令（已存在则不覆盖）。
- `.gitignore`：基础条目 + 所选技术栈的条目（与已有文件合并、去重）。
- `--git` 时额外执行 `git init`。

> JavaScript 与 TypeScript 只能选择其一：它们都会写 `package.json`，同时选择会造成覆盖。CLI 会直接报错，交互式菜单本身只有一个「JavaScript/TypeScript」入口。

## 命令行参数

```text
Usage: project-init-tool [OPTIONS]

Options:
  -n, --name <NAME>     项目名称（非交互模式下必填）
  -l, --lang <LANG>     技术栈，可重复或用逗号分隔
  -d, --dir <DIR>       在指定父目录下创建项目，默认当前目录
  -y, --yes             跳过确认，直接执行
      --force           目标目录已存在且非空时仍然继续
      --dry-run         只打印计划，不写文件、不执行命令
      --git             初始化 git 仓库
      --verbose         显示命令的完整输出
      --list-langs      列出支持的技术栈后退出
  -h, --help            打印帮助
  -V, --version         打印版本
```

技术栈标识符：`python`、`rust`、`go`、`java`、`js`、`ts`、`csharp`，并接受 `py`、`rs`、`golang`、`javascript`、`node`、`typescript`、`c#`、`cs`、`dotnet` 等别名。

## 行为细节

### 目标目录

- 默认在当前工作目录下创建 `<name>/`，可用 `--dir` 指定父目录；父目录不存在时会递归创建。
- 项目名称必须是合法标识符片段：字母开头，只含字母、数字、下划线，不能以 `_` 结尾、不能出现连续 `_`。
- 目标路径已存在但不是目录时直接报错。
- 目标目录非空时：
  - 非交互模式：报错并提示使用 `--force`。
  - 交互模式：询问是否继续。
  - `--force`：继续，但所有已存在的文件都跳过，不覆盖。

### 失败处理

- 命令不存在时给出安装提示；单个技术栈失败后继续执行其他技术栈。
- 例如当前只装了 .NET 运行时而没有 SDK 时：

```text
  [1/1] C#
      → dotnet new console --name CsDemo --output .
      ✘ 命令失败（退出码 155）：dotnet new console --name CsDemo --output .
        提示：当前只安装了 .NET 运行时，`dotnet new` 需要 .NET SDK
```

### 退出码

| 退出码 | 含义 |
| --- | --- |
| `0` | 全部成功（或 dry-run 完成、用户主动取消确认） |
| `1` | 部分技术栈失败，或其他运行时错误 |
| `2` | 命令行参数错误（clap 返回） |
| `130` | 用户按 `Esc` / `Ctrl+C` 取消 |

### 非 TTY 环境

stdin 或 stdout 不是终端时不会发起交互提问：

- 必须提供 `--name` 和 `--lang`，否则报错提示；
- 不会询问确认，直接执行（相当于隐含 `--yes`）。

## 项目结构

```text
src/
├── main.rs           # 入口：参数解析、目标目录检查、计划展示、汇总输出
├── cli.rs            # clap 命令行定义
├── lang.rs           # 技术栈枚举、标识符、依赖说明
├── name.rs           # 项目名校验与标识符派生（snake/kebab/pascal/java 包名）
├── prompt.rs         # inquire 交互提问
├── exec.rs           # 命令执行、文件写入、dry-run、缺失工具报错
└── scaffold/
    ├── mod.rs        # 计划模型、README/.gitignore 生成、执行与统计
    ├── python.rs
    ├── rust.rs
    ├── go.rs
    ├── java.rs
    ├── javascript.rs
    └── csharp.rs
tests/
└── cli.rs            # 端到端 CLI 测试（不依赖真实工具链）
```

新增一门语言只需要：在 `lang.rs` 添加枚举项，在 `scaffold/` 下实现 `Scaffolder` trait，并在 `scaffold/mod.rs` 的分发函数里注册。

## 开发

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

测试分两层：单元测试覆盖名称校验、标识符派生、`.gitignore` 合并、计划构建等；`tests/cli.rs` 通过真实二进制验证参数、模板落盘、`--force`、dry-run 等行为，不会调用 uv/cargo/go/dotnet。

## 与旧版 Python 实现的差异

| 项目 | Python 版 | Rust 版 |
| --- | --- | --- |
| 完成度 | `main.py` 只做了名称校验和部分问答，创建目录、各语言初始化均未实现 | 六种技术栈全部可用 |
| 创建位置 | 工具自身所在目录 | 当前工作目录，可用 `--dir` 指定 |
| 非交互 | 不支持 | `-n` / `-l` / `--yes` / `--dry-run` |
| 工具检查 | 在 Rust 分支里检查 `uv`（逻辑错误） | 按实际要执行的命令报错并给出安装提示 |
| 目录冲突 | 只打印「目录存在」 | 默认拒绝，`--force` 显式放行且不覆盖文件 |

## 已知限制

- Java 模板不包含 Gradle Wrapper，需要系统已安装 Gradle 8+；首次构建会生成 `.gradle/` 缓存。
- C# 需要的是 .NET SDK，仅有运行时无法执行 `dotnet new`。
- 多语言共用一个目录，官方工具各自生成自己的文件；除 JS/TS 外目前没有其他已知文件冲突。
- 主要在 Linux 上开发和验证，macOS/Windows 未做实际测试。
