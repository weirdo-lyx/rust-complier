# Rust 模式匹配中的 `default` 关键字实现

## 项目简介

本项目旨在 Rust 语言的模式匹配机制中引入一个新的关键字 `default`，作为 `_` 通配符的增强版本。`default` 关键字不仅能够匹配所有未被显式处理的情况，还能将匹配到的值绑定到一个名为 `default` 的变量上，从而允许开发者在默认分支中访问和处理该值。这极大地提升了模式匹配的灵活性和表达力，尤其适用于需要处理“其他所有情况”并对其进行操作的场景。

## 特性

- **增强的通配符模式**：`default` 关键字作为一种新的模式，能够匹配任何值。
- **值绑定能力**：与 `_` 不同，`default` 模式会将匹配到的值绑定到 `default` 变量，可在分支代码块中使用。
- **弱关键字设计**：`default` 被设计为弱关键字，最大限度地减少了对现有 Rust 代码的兼容性影响。
- **与现有语法无缝集成**：在 `match` 表达式、`if let`、`while let` 等模式匹配场景中均可使用。
- **通过官方 `x.py` 编译和测试**：确保了与 Rust 官方工具链的兼容性。

## 构建与运行

本项目基于 Rust 1.90.0 版本（兼容 1.92.0 实现）进行开发。要构建和运行本项目，请遵循以下步骤：

### 1. 克隆 Rust 编译器仓库

首先，您需要克隆 Rust 官方编译器仓库，并切换到本项目所基于的特定版本。

```bash
git clone https://github.com/rust-lang/rust.git
cd rust
# 如果需要，可以切换到特定版本，例如：
# git checkout <commit_hash_for_1.90.0_or_compatible>
```

### 2. 应用本项目修改

将本项目提供的修改（主要是 `compiler/rustc_parse/src/parser/pat.rs` 文件中的改动）应用到您的 Rust 编译器仓库中。

### 3. 配置和构建 Rust 编译器

使用 `x.py` 工具链配置和构建 Rust 编译器。这可能需要一些时间。

```bash
# 配置构建环境
python x.py setup

# 构建 Stage 1 编译器及标准库
# 这将编译一个能够编译 Rust 代码的编译器版本
python x.py build --stage 1 library
```

### 4. 编译示例代码

本项目提供了一个示例文件 `test_default_match.rs`，展示了 `default` 关键字的用法。使用您刚刚构建的 Stage 1 编译器来编译它：

```bash
# 确保您在 Rust 仓库的根目录
# 编译 test_default_match.rs
./build/host/stage1/bin/rustc.exe test_default_match.rs
```

这将在当前目录下生成一个可执行文件 `test_default_match.exe` (在 Windows 上) 或 `test_default_match` (在 Linux/macOS 上)。

### 5. 运行示例

运行编译后的示例程序，观察 `default` 关键字的行为：

```bash
./test_default_match.exe # 或者 ./test_default_match
```

预期输出：

```
default: 42
Got value: 5
other point: (1, 2)
```

## 技术报告

关于 `default` 关键字的详细技术方案、设计思路、实现路径、测试验证方法及结果分析，请参阅 `default_pattern_matching.md` 文件。该文档详细阐述了从语法设计到编译器内部实现的各个方面。

## 兼容性

- 本项目修改已通过 Rust 官方 `x.py` 工具链的编译和测试。
- `default` 关键字被设计为弱关键字，在模式匹配上下文之外，它仍然可以作为普通标识符使用，最大限度地减少了对现有 Rust 代码的兼容性影响。
- 新增的 `default` 模式在语义上与普通标识符绑定保持一致，其生命周期、作用域和遮蔽规则与普通变量相同。
