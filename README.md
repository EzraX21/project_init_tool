# project-init-tool

[![CI](https://github.com/EzraX21/project_init_tool/actions/workflows/ci.yml/badge.svg)](https://github.com/EzraX21/project_init_tool/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/EzraX21/project_init_tool?display_name=tag)](https://github.com/EzraX21/project_init_tool/releases/latest)

交互式多语言项目脚手架工具。用 Rust 重写了原先的 Python 版本，支持一次选择多种技术栈，在同一个项目目录里生成对应的骨架。每种语言默认使用最现代的包管理器（对标 cargo 的一体化体验），也可以按项目或按次切换。

```text
$ project-init-tool
? 请输入您的项目名称： my_app
? 项目技术栈（空格选择，回车确认）： Python、Rust
...
  [Python · uv]
      → uv init --name my_app --vcs none --no-readme .
  [Rust]
      → cargo init --name my_app --vcs none .
...
✔ 创建完成：/home/you/my_app
```

## 功能

- **交互式创建**：项目名称、技术栈多选、创建前确认，全部中文提示。
- **非交互式创建**：`-n` / `-l` / `--dir` / `--yes`，适合脚本和 CI。
- **短命令**：安装后同时提供 `project-init-tool` 和 `pit`，功能完全一致。
- **包管理器可选**：默认 Python→uv、Java→Gradle、JavaScript/TypeScript→pnpm；可用 `--pm` 临时覆盖，或写进配置文件长期生效。
- **官方工具优先**：Python 用 `uv init`，Rust 用 `cargo init`，Go 用 `go mod init`，C# 用 `dotnet new console`；Java、JavaScript/TypeScript 以及 Poetry/PDM 使用内置模板。
- **失败可恢复**：某个技术栈初始化失败（例如没装工具链）不会中断其他技术栈，结束时汇总并以非 0 退出。
- **不破坏已有内容**：目标目录非空时默认拒绝；`--force` 继续，但已存在的文件一律跳过，`.gitignore` 采用合并而不是覆盖。
- **预演**：`--dry-run` 只打印计划，不写文件、不执行命令。
- **可选 Git**：`--git` 在生成完成后 `git init`。
- **自动发布**：推 `v*` tag 触发多平台构建，产出 zip + SHA256SUMS 并发布到 GitHub Releases。

## 安装

### 一键安装（推荐）

```bash
curl -fsSL https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.sh | sh
```

脚本会识别 Linux/macOS 与架构，从最新 Release 下载 zip，校验 SHA256 后安装。默认安装目录：有 `/usr/local/bin` 写权限时用它，否则用 `~/.local/bin`。安装后同时可用：

```bash
project-init-tool --version
pit --version
```

可选环境变量（写在 `sh` 前面，而不是 `curl` 前面）：

```bash
# 安装固定版本
curl -fsSL https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.sh | PIT_VERSION=0.1.0 sh

# 安装到自定义目录
curl -fsSL https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.sh | PIT_INSTALL_DIR="$HOME/bin" sh
```

| 变量 | 说明 | 默认 |
| --- | --- | --- |
| `PIT_VERSION` | 安装指定版本，可带或不带 `v` | `latest` |
| `PIT_INSTALL_DIR` | 安装目录 | `/usr/local/bin` 或 `~/.local/bin` |
| `PIT_BASE_URL` | 覆盖下载地址（镜像、离线测试） | GitHub Releases |
| `PIT_REPO` | 覆盖仓库 | `EzraX21/project_init_tool` |

Windows（PowerShell，x64）：

```powershell
irm https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.ps1 | iex
```

默认安装到 `%LOCALAPPDATA%\project-init-tool\bin`，并写入用户 PATH（新终端生效）。目前只提供 x64 构建。

### 从源码

```bash
cargo install --path .        # 同时安装 project-init-tool 与 pit
# 或者
cargo build --release
```

### 手动下载

从 [Releases](https://github.com/EzraX21/project_init_tool/releases/latest) 下载对应平台的 zip，解压后把 `project-init-tool` 和 `pit` 放进 PATH 中的目录即可。

## CI / CD 与发布

- **CI**：push 到 `main` 或提交 PR 时运行 `fmt`、`clippy`、`test`，测试覆盖 Linux、macOS、Windows。
- **CD**：推送 `v*` tag 时自动构建并发布 GitHub Release。

发布产物命名：

```text
project-init-tool-<version>-<target>.zip
```

| target | 平台 |
| --- | --- |
| `x86_64-unknown-linux-musl` | Linux x86_64（静态链接，兼容多数发行版） |
| `aarch64-unknown-linux-musl` | Linux arm64 |
| `x86_64-apple-darwin` | macOS Intel |
| `aarch64-apple-darwin` | macOS Apple Silicon |
| `x86_64-pc-windows-msvc` | Windows x64 |

每个 zip 内含 `project-init-tool`、`pit`、`README.md`、`project-init.toml`；Release 同时提供 `SHA256SUMS`、`install.sh`、`install.ps1`。

发布流程：

```bash
# 1. 修改 Cargo.toml 中的 version
# 2. 提交并推送
git tag v0.1.0
git push origin v0.1.0
```

tag 与 `Cargo.toml` 版本不一致时，发布工作流会直接失败。

## 使用

### 交互式

```bash
project-init-tool
```

流程：

1. 输入项目名称（默认 `test`，按回车接受默认值）。
2. 用空格勾选技术栈，回车确认；勾选「JavaScript/TypeScript」后会再询问具体是 JS 还是 TS。
3. 查看创建计划（会标出每个技术栈使用的包管理器），确认后执行。

按 `Esc` 或 `Ctrl+C` 取消，退出码为 `130`。

### 非交互式

```bash
# 在 ./my_app 下同时生成 Python 和 Rust 项目
project-init-tool -n my_app -l python,rust --yes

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

### 切换包管理器

```bash
# 这一次用 Maven 而不是 Gradle
project-init-tool -n api -l java --pm java=maven --yes

# 这一次用 Poetry 而不是 uv
project-init-tool -n svc -l python --pm python=poetry --yes

# 一次覆盖多个语言
project-init-tool -n full -l python,java,ts --pm python=pdm,java=maven,js=npm --yes

# 用指定配置文件（不再读取默认位置）
project-init-tool --config ./ci.toml -n api -l java --yes

# 忽略所有配置文件
project-init-tool --no-config -n api -l java --yes
```

## 包管理器

| 技术栈 | 默认 | 可选 | 生成差异 |
| --- | --- | --- | --- |
| Python | `uv` | `poetry`、`pdm` | uv 调用官方 `uv init`；Poetry/PDM 生成对应的 `pyproject.toml` + `main.py` |
| Java | `gradle` | `maven` | Gradle 生成 `build.gradle.kts`，Maven 生成 `pom.xml` |
| JavaScript / TypeScript | `pnpm` | `npm`、`yarn`、`bun` | `package.json` 与源码相同，只有安装/运行命令不同 |
| Rust | `cargo` | — | — |
| Go | `go modules` | — | — |
| C# | `dotnet` (NuGet) | — | — |

默认值的选取标准是“一个工具负责依赖、构建、运行”，与 cargo 的体验对齐。JavaScript 和 TypeScript 共用同一个 `javascript` 配置项。

### 配置文件

两个位置，后者覆盖前者：

| 位置 | 用途 |
| --- | --- |
| `$XDG_CONFIG_HOME/project-init-tool/config.toml`（通常是 `~/.config/project-init-tool/config.toml`） | 用户级默认 |
| `./project-init.toml` | 当前目录的项目级默认 |

优先级从低到高：**内置默认值 → 用户配置 → 项目配置 → `--pm`**。显式传 `--config <FILE>` 时只读该文件（不再读上面两个位置）；`--no-config` 则完全忽略配置文件，只用默认值和 `--pm`。

配置文件格式：

```toml
[package_managers]
python = "uv"          # uv | poetry | pdm
java = "gradle"        # gradle | maven
javascript = "pnpm"    # pnpm | npm | yarn | bun（同时作用于 JavaScript 和 TypeScript）
```

未写的键沿用上一级的值。生成一份带注释的默认配置：

```bash
project-init-tool --init-config          # 写入用户配置目录
project-init-tool --init-config --force   # 覆盖已存在的文件
```

查看当前生效的配置、命中来源和实际读取的文件：

```text
$ project-init-tool --show-config
包管理器：
  python      uv       默认
  java        maven    配置文件 /home/you/.config/project-init-tool/config.toml
  javascript  pnpm     默认
...
```

配置文件写错（未知键、非法值、TOML 语法错误）会指出文件路径并退出，不会带着错误配置继续执行。

## 支持的技术栈

| 技术栈 | 默认生成方式 | 需要 | 主要产物 |
| --- | --- | --- | --- |
| Python | `uv init --name <name> --vcs none --no-readme .` | [uv](https://docs.astral.sh/uv/) | `pyproject.toml`、`.python-version`、`src/<module>/__init__.py` |
| Python（poetry/pdm） | 内置模板 | Poetry 2+ / PDM 2+ | `pyproject.toml`、`main.py` |
| Rust | `cargo init --name <name> --vcs none .` | Rust 工具链 | `Cargo.toml`、`src/main.rs` |
| Go | `go mod init <name>` + 内置 `main.go` | Go | `go.mod`、`main.go` |
| Java（Gradle） | 内置 Gradle Kotlin DSL 模板 | Gradle 8+、JDK 17+ | `settings.gradle.kts`、`build.gradle.kts`、`src/main/java/<pkg>/Main.java` |
| Java（Maven） | 内置 Maven 模板 | Maven 3.9+、JDK 17+ | `pom.xml`、`src/main/java/<pkg>/Main.java` |
| JavaScript | 内置 ESM 模板 | Node.js 20+ | `package.json`、`src/index.js` |
| TypeScript | 内置 ESM + tsc 模板 | Node.js 20+ | `package.json`、`tsconfig.json`、`src/index.ts` |
| C# | `dotnet new console --name <PascalName> --output .` | .NET SDK | `<PascalName>.csproj`、`Program.cs` |

无论选择哪些技术栈，还会生成：

- `README.md`：项目说明 + 各技术栈（含包管理器）的快速开始命令（已存在则不覆盖）。
- `.gitignore`：基础条目 + 所选技术栈的条目（与已有文件合并、去重）。
- `--git` 时额外执行 `git init`。

> JavaScript 与 TypeScript 只能选择其一：它们都会写 `package.json`，同时选择会造成覆盖。CLI 会直接报错，交互式菜单本身只有一个「JavaScript/TypeScript」入口。

## 命令行参数

```text
Usage: project-init-tool [OPTIONS]

Options:
  -n, --name <NAME>      项目名称（非交互模式下必填）
  -l, --lang <LANG>      技术栈，可重复或用逗号分隔
  -d, --dir <DIR>        在指定父目录下创建项目，默认当前目录
  -y, --yes              跳过确认，直接执行
      --force            目标目录已存在且非空时仍然继续
      --dry-run          只打印计划，不写文件、不执行命令
      --git              初始化 git 仓库
      --verbose          显示命令的完整输出
      --list-langs       列出支持的技术栈后退出
      --pm <LANG=PM>     覆盖包管理器，如 python=poetry、java=maven、js=npm
      --config <FILE>    使用指定的配置文件（不再读取默认位置）
      --no-config        忽略所有配置文件
      --init-config      将默认配置写入用户配置目录后退出
      --show-config      显示生效的包管理器与配置文件后退出
  -h, --help             打印帮助
  -V, --version          打印版本
```

技术栈标识符：`python`、`rust`、`go`、`java`、`js`、`ts`、`csharp`，并接受 `py`、`rs`、`golang`、`javascript`、`node`、`typescript`、`c#`、`cs`、`dotnet` 等别名。

`--pm` 的语言名接受 `python`/`py`、`java`、`javascript`/`js`/`node`/`typescript`/`ts`；包管理器名见上一节。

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
| `0` | 全部成功（或 dry-run / show-config / init-config 完成、用户主动取消确认） |
| `1` | 部分技术栈失败，或配置/参数等运行时错误 |
| `2` | 命令行参数错误（clap 返回，例如未知的 `--lang` 值） |
| `130` | 用户按 `Esc` / `Ctrl+C` 取消 |

### 非 TTY 环境

stdin 或 stdout 不是终端时不会发起交互提问：

- 必须提供 `--name` 和 `--lang`，否则报错提示；
- 不会询问确认，直接执行（相当于隐含 `--yes`）。

## 项目结构

```text
src/
├── lib.rs            # 命令实现与 run_cli 入口
├── main.rs           # project-init-tool 入口
├── bin/pit.rs        # pit 短命令入口
├── cli.rs            # clap 命令行定义
├── config.rs         # 包管理器枚举、配置文件读取/合并、--pm 解析
├── lang.rs           # 技术栈枚举、标识符、依赖说明
├── name.rs           # 项目名校验与标识符派生（snake/kebab/pascal/java 包名）
├── prompt.rs         # inquire 交互提问
├── exec.rs           # 命令执行、文件写入、dry-run、缺失工具报错
└── scaffold/
    ├── mod.rs        # 计划模型、README/.gitignore 生成、执行与统计
    ├── python.rs     # uv / Poetry / PDM
    ├── rust.rs
    ├── go.rs
    ├── java.rs       # Gradle / Maven
    ├── javascript.rs # pnpm / npm / yarn / bun
    └── csharp.rs
tests/
└── cli.rs            # 端到端 CLI 测试（不依赖真实工具链）
.github/workflows/
├── ci.yml            # fmt / clippy / test（Linux、macOS、Windows）
└── release.yml       # tag 触发多平台构建、zip、SHA256SUMS、Release
install.sh            # Linux / macOS 一键安装
install.ps1           # Windows 一键安装
```

新增一门语言：在 `lang.rs` 添加枚举项，在 `scaffold/` 下实现 `Scaffolder` trait，并在 `scaffold/mod.rs` 的分发函数里注册。新增包管理器：在 `config.rs` 的对应枚举里加一项，然后在相应 `scaffold` 模块里处理它的生成方式与命令。

## 开发

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI 会执行同样的命令；发布前可以用本地脚本验证安装包（先 `cargo build --release`，再按 `.github/workflows/release.yml` 的打包步骤造 zip 和 `SHA256SUMS`，用 `PIT_BASE_URL=file://... sh install.sh` 安装到临时目录）。

测试分三层：单元测试覆盖名称校验、标识符派生、配置解析/优先级、`.gitignore` 合并、计划构建；`tests/cli.rs` 通过真实二进制验证参数、模板落盘、`--force`、dry-run、配置文件与 `--pm` 覆盖，不会调用 uv/cargo/go/dotnet 等外部工具。新增的包管理器分支另外做过真实工具链验证（见下）。

## 与旧版 Python 实现的差异

| 项目 | Python 版 | Rust 版 |
| --- | --- | --- |
| 完成度 | `main.py` 只做了名称校验和部分问答，创建目录、各语言初始化均未实现 | 六种技术栈全部可用 |
| 创建位置 | 工具自身所在目录 | 当前工作目录，可用 `--dir` 指定 |
| 非交互 | 不支持 | `-n` / `-l` / `--yes` / `--dry-run` |
| 包管理器 | 固定检查 `uv`（且在 Rust 分支里，逻辑错误） | 默认现代方案，可用配置文件或 `--pm` 切换 |
| 工具检查 | 无 | 按实际要执行的命令报错并给出安装提示 |
| 目录冲突 | 只打印「目录存在」 | 默认拒绝，`--force` 显式放行且不覆盖文件 |

## 已知限制

- Java 模板不包含 Gradle Wrapper / Maven Wrapper，需要系统已安装 Gradle 8+ 或 Maven 3.9+；首次构建会下载依赖并生成缓存目录。
- C# 需要的是 .NET SDK，仅有运行时无法执行 `dotnet new`。
- 多语言共用一个目录，官方工具各自生成自己的文件；除 JS/TS 外目前没有其他已知文件冲突。
- 包管理器验证情况：uv、cargo、go、Java（Gradle 与 Maven）、Poetry、PDM、pnpm、npm 已用真实工具链跑通；Yarn 和 Bun 目前只切换命令与文档，未在本机实机验证。
- Windows 安装脚本目前只支持 x64，未提供 arm64 构建。
- macOS 下载的二进制没有签名，首次运行如被 Gatekeeper 拦截，可执行 `xattr -d com.apple.quarantine /path/to/project-init-tool`。
- 主要在 Linux 上开发和验证，macOS/Windows 的 CI 会跑测试，但未做人工实机验证。
