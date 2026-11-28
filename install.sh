#!/bin/sh
# project-init-tool / pit 一键安装脚本
#
# 用法:
#   curl -fsSL https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.sh | sh
#
# 可选环境变量:
#   PIT_VERSION=0.1.0      安装指定版本（默认 latest）
#   PIT_INSTALL_DIR=/path  指定安装目录（默认有权限时 /usr/local/bin，否则 ~/.local/bin）
#   PIT_BASE_URL=url       覆盖下载地址（镜像或本地测试）
#   PIT_REPO=owner/repo    覆盖仓库

set -eu

REPO="${PIT_REPO:-EzraX21/project_init_tool}"
VERSION="${PIT_VERSION:-latest}"
INSTALL_DIR="${PIT_INSTALL_DIR:-}"

say() { printf '%s\n' "$*"; }
die() {
    printf '错误: %s\n' "$*" >&2
    exit 1
}
have() { command -v "$1" >/dev/null 2>&1; }

# --- 安装目录 ---
if [ -z "$INSTALL_DIR" ]; then
    if [ -w /usr/local/bin ] 2>/dev/null; then
        INSTALL_DIR=/usr/local/bin
    else
        INSTALL_DIR="${HOME:?HOME 未设置}/.local/bin"
    fi
fi
mkdir -p "$INSTALL_DIR" || die "无法创建安装目录 $INSTALL_DIR"

# --- 平台 ---
os=$(uname -s 2>/dev/null || echo unknown)
arch=$(uname -m 2>/dev/null || echo unknown)
case "$os" in
Linux)
    case "$arch" in
    x86_64 | amd64) target=x86_64-unknown-linux-musl ;;
    aarch64 | arm64) target=aarch64-unknown-linux-musl ;;
    *) die "不支持的 Linux 架构: $arch（目前提供 x86_64 与 aarch64）" ;;
    esac
    ;;
Darwin)
    case "$arch" in
    x86_64) target=x86_64-apple-darwin ;;
    arm64 | aarch64) target=aarch64-apple-darwin ;;
    *) die "不支持的 macOS 架构: $arch" ;;
    esac
    ;;
MINGW* | MSYS* | CYGWIN*)
    die "Windows 请使用 install.ps1: irm https://raw.githubusercontent.com/${REPO}/main/install.ps1 | iex"
    ;;
*)
    die "不支持的操作系统: $os"
    ;;
esac

# --- 下载地址 ---
if [ -n "${PIT_BASE_URL:-}" ]; then
    base="$PIT_BASE_URL"
elif [ "$VERSION" = "latest" ]; then
    base="https://github.com/${REPO}/releases/latest/download"
else
    tag="$VERSION"
    case "$tag" in v*) ;; *) tag="v$tag" ;; esac
    base="https://github.com/${REPO}/releases/download/${tag}"
fi

# --- 下载工具 ---
if have curl; then
    fetch() { curl -fsSL "$1"; }
    download() { curl -fsSL "$1" -o "$2"; }
elif have wget; then
    fetch() { wget -qO- "$1"; }
    download() { wget -qO "$2" "$1"; }
else
    die "需要 curl 或 wget"
fi

tmp=$(mktemp -d) || die "无法创建临时目录"
trap 'rm -rf "$tmp"' EXIT INT TERM HUP

say "获取校验文件: $base/SHA256SUMS"
fetch "$base/SHA256SUMS" >"$tmp/SHA256SUMS" || die "下载失败，请检查版本与网络: $base/SHA256SUMS"

archive=$(
    awk -v suffix="-$target.zip" '{
        name = $2
        sub(/^\*/, "", name)
        if (length(name) >= length(suffix) && substr(name, length(name) - length(suffix) + 1) == suffix) {
            print name
            exit
        }
    }' "$tmp/SHA256SUMS"
)
if [ -z "$archive" ]; then
    say "SHA256SUMS 内容:"
    cat "$tmp/SHA256SUMS" >&2 || true
    die "没有找到目标平台 $target 的压缩包"
fi

say "下载 $archive"
download "$base/$archive" "$tmp/$archive" || die "下载失败: $base/$archive"

# --- 校验 ---
expected=$(awk -v name="$archive" '$2 == name || $2 == "*" name { print $1; exit }' "$tmp/SHA256SUMS")
if have sha256sum; then
    actual=$(sha256sum "$tmp/$archive" | awk '{print $1}')
elif have shasum; then
    actual=$(shasum -a 256 "$tmp/$archive" | awk '{print $1}')
else
    die "需要 sha256sum 或 shasum 校验下载内容"
fi
[ -n "$expected" ] || die "SHA256SUMS 中缺少 $archive 的校验值"
[ "$expected" = "$actual" ] || die "SHA256 校验失败: $archive"
say "校验通过"

# --- 解压 ---
if have unzip; then
    unzip -q "$tmp/$archive" -d "$tmp/extract" || die "解压失败"
elif have python3; then
    python3 -m zipfile -e "$tmp/$archive" "$tmp/extract" || die "解压失败"
else
    die "需要 unzip 或 python3 来解压"
fi

src=$(find "$tmp/extract" -type f \( -name project-init-tool -o -name project-init-tool.exe \) | head -n 1)
[ -n "$src" ] || die "压缩包内没有找到 project-init-tool"
srcdir=$(dirname "$src")

for bin in project-init-tool pit; do
    [ -f "$srcdir/$bin" ] || continue
    if have install; then
        install -m 0755 "$srcdir/$bin" "$INSTALL_DIR/$bin"
    else
        cp "$srcdir/$bin" "$INSTALL_DIR/$bin"
        chmod 0755 "$INSTALL_DIR/$bin"
    fi
    say "已安装 $INSTALL_DIR/$bin"
done

"$INSTALL_DIR/project-init-tool" --version || die "安装后无法运行，请确认架构匹配"
say ""
say "安装完成。命令: project-init-tool（短命令: pit）"

case ":$PATH:" in
*":$INSTALL_DIR:"*) ;;
*)
    say ""
    say "提示: $INSTALL_DIR 不在 PATH 中，把下面一行加入 ~/.bashrc 或 ~/.zshrc："
    say "  export PATH=\"$INSTALL_DIR:\$PATH\""
    say "然后执行: source ~/.bashrc"
    ;;
esac
