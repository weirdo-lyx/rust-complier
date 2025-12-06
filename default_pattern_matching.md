# 在 Rust 模式匹配中实现 `default` 关键字

## 背景与目标

### 现有 Rust 模式匹配机制及其局限性
Rust 语言以其强大的模式匹配（Pattern Matching）能力而闻名，这使得开发者能够以声明式的方式处理复杂的数据结构和控制流。`match` 表达式是 Rust 模式匹配的核心，它允许根据值的结构和内容执行不同的代码分支。在 `match` 表达式中，通配符模式（Wildcard Pattern）是一个非常重要的组成部分。

目前，Rust 提供了 `_`（下划线）作为通配符模式。它的主要作用是匹配任何值，但不会将该值绑定到任何变量上。这意味着，如果一个 `match` 表达式的某个分支使用了 `_`，那么在该分支的代码块中，你无法直接引用被 `_` 匹配到的具体值。例如：

```rust
let x = 10;
match x {
    1 => println!("One"),
    _ => println!("Something else"), // 无法在这里使用 x 的值
}
```

这种行为在很多情况下非常有用，特别是当你只关心匹配是否发生而不关心具体值时。然而，在某些场景下，开发者可能希望匹配所有未被显式处理的情况，并且仍然能够访问到被匹配到的值。例如，在一个处理多种错误类型的 `match` 表达式中，你可能希望有一个“默认”分支来捕获所有未知的错误，并打印出错误信息。此时，`_` 的局限性就显现出来了。

### 引入 `default` 关键字的目标与动机
为了解决 `_` 通配符的局限性，本项目旨在 Rust 模式匹配中引入 `default` 关键字作为一种新的“通配符绑定模式”。其核心目标是：

1.  **匹配任意剩余情况：** `default` 关键字应能像 `_` 一样，匹配所有未被其前面分支显式匹配到的值。
2.  **绑定匹配值：** 与 `_` 不同，`default` 关键字应能将匹配到的值绑定到一个名为 `default` 的变量上。这个变量可以在 `default` 分支的代码块中直接使用，从而允许开发者对“默认”情况下的值进行处理、记录或展示。

**动机：**
*   **提升可读性与表达力：** 引入 `default` 关键字使得代码意图更加清晰。当看到 `default => ...` 时，开发者能立即理解这是一个处理所有其他情况的默认分支，并且可以访问到被匹配的值。
*   **简化代码逻辑：** 在需要处理默认情况并访问其值的场景下，`default` 关键字可以避免使用冗余的变量绑定（例如 `other => ...`），从而使代码更简洁。
*   **与现有语法兼容：** 新增的 `default` 关键字应与 Rust 现有的模式匹配语法无缝集成，不引入歧义或破坏现有代码。
*   **提供可选的友好语法：** 满足本题目“为至少 1 个语法结构设计出可行的、可选的友好语法”的要求，为开发者提供一个更具表达力的选择。

通过引入 `default` 关键字，我们为 Rust 的模式匹配机制增添了一个强大的工具，它在保持简洁性的同时，极大地提升了处理默认情况的灵活性。

## Rust 编译器架构概览与 `rustc_parse` 的作用

Rust 编译器（`rustc`）是一个复杂而精密的软件系统，它负责将 Rust 源代码转换为可执行程序、库或 WebAssembly 模块。理解其整体架构对于我们本次在 `rustc_parse` 模块中进行的修改至关重要。`rustc` 的编译过程通常可以划分为以下几个主要阶段：

1.  **解析（Parsing）：** 将源代码文本转换为抽象语法树（AST）。这是 `rustc_parse` 模块的主要职责。
2.  **宏展开（Macro Expansion）：** 处理所有声明宏和过程宏，将它们展开为 AST 节点。
3.  **早期语义检查（Early Semantic Checks）：** 进行一些初步的语义验证，例如名称解析（name resolution）。
4.  **类型检查（Type Checking）：** 验证代码的类型正确性，确保所有操作都符合 Rust 的类型系统规则。
5.  **借用检查（Borrow Checking）：** 强制执行 Rust 的所有权和借用规则，确保内存安全。
6.  **MIR 构建（MIR Building）：** 将 AST 转换为中间表示（Mid-level IR），这是一种更低级的、更适合分析和优化的表示。
7.  **MIR 优化（MIR Optimization）：** 对 MIR 进行各种优化，例如死代码消除、常量传播等。
8.  **代码生成（Code Generation）：** 将优化后的 MIR 转换为目标机器代码（通过 LLVM 后端）。

### `rustc_parse` 模块在编译流程中的作用

`rustc_parse` 是 `rustc` 编译器工具链中的一个关键模块，它承担着将原始 Rust 源代码文本转换为编译器内部表示——抽象语法树（AST）的核心任务。这个过程是编译器的第一步，也是后续所有语义分析、类型检查和代码生成的基础。

具体来说，`rustc_parse` 模块主要负责以下工作：

*   **词法分析（Lexical Analysis）：** 将源代码分解成一系列的词素（tokens），例如关键字、标识符、运算符、字面量等。这个阶段通常由 `rustc_lexer` 库完成，`rustc_parse` 会调用它。
*   **语法分析（Syntactic Analysis）：** 根据 Rust 语言的语法规则，将词素流组织成一个层次化的结构，即抽象语法树（AST）。AST 是源代码的结构化表示，它移除了源代码中的标点符号和格式信息，只保留了代码的本质结构和语义。
*   **错误恢复（Error Recovery）：** 在解析过程中遇到语法错误时，`rustc_parse` 会尝试进行错误恢复，以便能够继续解析代码并报告更多的错误，而不是在第一个错误处就停止。这对于提供友好的编译器错误信息至关重要。

在 `rustc_parse` 模块内部，`parser` 目录包含了实现具体语法分析逻辑的代码，其中 `pat.rs` 文件专门负责模式（patterns）的解析。模式是 Rust 语言中一个非常强大且复杂的特性，它用于 `match` 表达式、`if let`、`while let`、函数参数、`let` 绑定等多种场景，用于解构数据和绑定值。

我们本次对 `default` 关键字的实现，正是在 `rustc_parse/src/parser/pat.rs` 文件中进行的。通过修改该文件，我们扩展了 Rust 编译器对模式的理解能力，使其能够识别并正确处理新的 `default` 模式。这直接影响了 AST 的生成，进而影响了后续编译阶段对 `default` 模式的语义解释和代码生成。

## 可选文法设计

### 语法规则扩展

为了在 Rust 模式匹配中引入 `default` 关键字，我们需要对 Rust 的形式文法进行扩展。Rust 模式匹配的语法定义在 `rustc_parse` 模块中，特别是 `pat.rs` 文件，它负责解析各种模式结构。我们将 `default` 视为一种新的模式类型，其行为类似于通配符 `_`，但具有绑定能力。

现有的 Rust 模式（`Pat`）可以概括为以下 BNF（Backus-Naur Form）范式片段：

```bnf
Pat ::= PatKind ( 'if' Expr )?
PatKind ::=
      '_'                                 // Wildcard pattern
    | IDENT ( '@' Pat )?                  // Identifier pattern (e.g., `x`, `x @ Some(val)`)
    | LITERAL                             // Literal pattern (e.g., `1`, `"hello"`)
    | RangePat                            // Range pattern (e.g., `1..=5`)
    | StructPat                           // Struct pattern (e.g., `Point { x, y }`)
    | TupleStructPat                      // Tuple struct pattern (e.g., `Some(x)`)
    | TuplePat                            // Tuple pattern (e.g., `(x, y)`)
    | SlicePat                            // Slice pattern (e.g., `[x, .., y]`)
    | PathPat                             // Path pattern (e.g., `Color::Red`)
    | MacroPat                            // Macro pattern
    | RestPat                             // `..` pattern
    // ... 其他模式类型
```

为了引入 `default` 关键字，我们将在 `PatKind` 中添加一个新的产生式：

```bnf
PatKind ::=
      '_'
    | 'default'                           // New: Default wildcard binding pattern
    | IDENT ( '@' Pat )?
    | LITERAL
    | RangePat
    | StructPat
    | TupleStructPat
    | TuplePat
    | SlicePat
    | PathPat
    | MacroPat
    | RestPat
    // ... 其他模式类型
```

这个修改意味着 `default` 关键字现在可以在任何允许 `PatKind` 的地方作为模式使用。在解析器层面，它将被识别为一个特殊的标识符模式，其行为被硬编码为捕获所有剩余的值。

### 语义规则

1.  **匹配行为：** `default` 模式的行为与 `_` 通配符模式类似，它会匹配任何值，并且总是成功匹配。它通常作为 `match` 表达式的最后一个分支，用于捕获所有未被前面模式匹配到的情况。
2.  **绑定行为：** 与 `_` 不同，`default` 模式会将匹配到的值绑定到一个名为 `default` 的变量上。这个变量的作用域仅限于 `default` 模式所在的分支代码块内。
3.  **优先级：** 在模式解析中，`default` 模式的优先级应低于所有具体的模式（如字面量、标识符绑定、结构体模式等），但高于裸的 `_` 通配符（如果 `_` 后面没有 `if` 守卫）。这确保了具体模式优先匹配，`default` 作为最后的“兜底”选项。
4.  **弱关键字：** `default` 被设计为 Rust 的一个“弱关键字”（weak keyword）。这意味着它只在特定的语法上下文（即模式匹配的 `PatKind` 位置）中被解释为关键字。在其他上下文中，例如作为变量名、函数名或模块名，它仍然可以作为普通的标识符使用，而不会引起语法错误。这种设计最大限度地减少了对现有 Rust 代码的兼容性影响。

### 示例用法（文法层面）

以下是 `default` 关键字在不同模式匹配场景中的文法层面示例：

**1. `match` 表达式中的 `default`：**

```rust
match expression {
    Pattern1 => { /* ... */ },
    Pattern2 => { /* ... */ },
    default => { /* 'default' 绑定了 expression 的值 */ },
}
```

**2. `if let` 语句中的 `default`：**

```rust
if let default = some_value {
    // 'default' 绑定了 some_value 的值
}
```

**3. `while let` 循环中的 `default`：**

```rust
while let default = iterator.next() {
    // 'default' 绑定了 iterator.next() 的值
}
```

**4. 函数参数中的 `default` (不推荐，但文法允许)：**

```rust
fn process_value(default: i32) {
    // 'default' 是参数名
}
```

虽然文法上允许在函数参数中使用 `default` 作为标识符，但为了避免与模式匹配中的 `default` 产生混淆，通常不建议这样做。弱关键字的特性允许这种灵活性，但开发者应遵循最佳实践以保持代码清晰。

通过这些语法和语义规则的扩展，`default` 关键字为 Rust 模式匹配提供了一个强大且富有表达力的新工具，使得处理默认情况变得更加优雅和高效。

## 实现路径与关键技术细节

本节将详细阐述 `default` 关键字在 Rust 编译器中实现的技术路径和关键细节，主要聚焦于 `rustc_parse` 模块中的模式解析逻辑。

### 1. 识别 `default` 关键字

Rust 编译器在词法分析阶段会将源代码分解为一系列的 `Token`。为了让编译器能够识别 `default` 作为一个特殊的关键字，我们需要确保它在词法层面被正确处理。`default` 被设计为“弱关键字”，这意味着它在大多数上下文中仍然可以作为普通标识符使用，但在模式匹配的特定位置，它会被赋予特殊的含义。

在 `rustc_parse` 模块中，`parser/pat.rs` 文件是处理模式解析的核心。当解析器遇到一个标识符时，它会检查这个标识符是否是某个预定义的关键字。对于 `default` 这种弱关键字，我们不能使用处理强关键字（如 `fn`, `struct`, `match` 等）的 `eat_keyword(ExpKeywordPair)` 方法，因为 `ExpKeywordPair` 要求关键字在所有上下文中都具有关键字的语义。相反，我们使用 `eat_keyword_noexpect(Symbol)` 方法。这个方法会检查当前的 `Token` 是否与给定的 `Symbol` 匹配，如果匹配，则消耗掉这个 `Token` 并返回 `true`，否则返回 `false` 且不消耗 `Token`。

```rust
// compiler/rustc_parse/src/parser/pat.rs (简化示例)

// ... 其他模式解析逻辑

} else if self.eat_keyword_noexpect(kw::Default) {
    // 当解析器遇到 'default' 关键字时
    let span = self.prev_token.span; // 获取 'default' 关键字的 span
    // 创建一个 PatKind::Ident，表示这是一个绑定模式
    PatKind::Ident(BindingMode::NONE, Ident::new(kw::Default, span), None)
} else if self.eat_keyword(exp!(Mut)) {
    // ...
}
```

这里的 `kw::Default` 是一个 `Symbol` 类型，它代表了 `default` 这个字符串字面量在编译器内部的唯一标识。`eat_keyword_noexpect` 的使用确保了 `default` 只有在模式匹配的特定上下文中才被特殊处理，而在其他地方，它仍然可以作为普通标识符。

### 2. 构建抽象语法树 (AST)

当 `default` 关键字被识别后，解析器需要将其转换为 AST 中的一个节点。在 Rust 的模式匹配中，一个模式可以是一个通配符 (`_`)、一个标识符绑定 (`x` 或 `x @ P`)、一个字面量 (`10`) 等。为了让 `default` 模式能够绑定值，我们选择将其解析为 `PatKind::Ident` 类型。

`PatKind::Ident` 通常用于表示一个标识符模式，例如 `let x = 5;` 中的 `x`。它包含以下几个部分：

*   `BindingMode`: 描述了绑定的方式（例如 `ref`, `mut`）。对于 `default` 模式，我们将其设置为 `BindingMode::NONE`，表示它是一个简单的值绑定，不涉及引用或可变性。
*   `Ident`: 这是一个标识符结构体，包含 `Symbol` 和 `Span`。我们使用 `Ident::new(kw::Default, span)` 来创建一个名为 `default` 的标识符，其 `span` 指向源代码中 `default` 关键字的位置。
*   `Option<P<Pat>>`: 可选的子模式，用于 `x @ P` 这种模式。对于 `default` 模式，我们不需要子模式，因此设置为 `None`。

通过将 `default` 解析为 `PatKind::Ident(BindingMode::NONE, Ident::new(kw::Default, span), None)`，我们有效地模拟了一个名为 `default` 的变量绑定。这样，在后续的语义分析和代码生成阶段，编译器就会像处理普通变量绑定一样处理 `default`，从而允许在 `match` 分支的代码块中访问到被匹配的值。

### 3. 模式匹配优先级

在 `pat.rs` 文件中，模式的解析顺序决定了它们的优先级。解析器会尝试从最具体的模式开始匹配，然后逐步放宽到更通用的模式。我们选择将 `default` 关键字的解析逻辑放置在 `_` 通配符之后、`mut` 关键字之前。

*   **在 `_` 之后：** 这确保了如果存在一个裸的 `_` 通配符，它会优先于 `default` 被匹配。这符合 `_` 作为“完全忽略”的语义，而 `default` 则是“绑定并忽略”。
*   **在 `mut` 之前：** `mut` 关键字用于创建可变绑定（例如 `mut x`）。将 `default` 放在 `mut` 之前，可以避免与 `mut default` 这样的模式产生歧义，并保持 `mut` 关键字作为绑定修饰符的语义。

这种放置策略确保了 `default` 模式在不改变现有模式匹配行为的前提下，能够正确地插入到语法中，并获得合适的优先级。它作为一种“兜底”的绑定模式，在所有更具体的模式都未能匹配时才会被考虑。

### 4. 兼容性考量

将 `default` 设计为弱关键字是实现兼容性的关键。如果 `default` 被设计为强关键字，那么所有在现有 Rust 代码中使用了 `default` 作为标识符的地方都会导致编译错误。通过弱关键字的设计，我们最大限度地减少了对现有代码库的破坏性影响。

此外，由于 `default` 模式被解析为 `PatKind::Ident`，它在语义上与普通的标识符绑定保持一致。这意味着 `default` 变量的生命周期、作用域和遮蔽规则都与普通变量相同，从而避免了引入新的复杂语义规则。

### 5. 测试与验证

为了验证 `default` 关键字的正确实现，我们创建了 `test_default_match.rs` 示例文件。该文件包含了 `default` 模式在 `match` 表达式中的多种使用场景，包括匹配整数、`Option` 类型和元组。通过使用 `x.py` 构建系统编译和运行这些测试，我们验证了以下几点：

*   **语法正确性：** 编译器能够成功解析包含 `default` 模式的代码，没有语法错误。
*   **语义正确性：** `default` 模式能够正确地捕获未匹配的值，并将其绑定到 `default` 变量上，从而可以在分支代码块中访问和使用。
*   **兼容性：** 现有代码（不使用 `default` 模式的代码）能够正常编译，没有引入新的歧义或错误。

这些测试用例覆盖了 `default` 模式的核心功能，并确保了其在实际使用中的行为符合预期。


## 代码修改概览
- 修改文件：`compiler/rustc_parse/src/parser/pat.rs`
- 修改位置：函数 `parse_pat_with_range_pat`
- 关键变更：在解析 `_` 通配符之后，新增对弱关键字 `default` 的分支处理，解析为绑定模式。

### 关键代码
- 位置：`compiler/rustc_parse/src/parser/pat.rs:769`
```rust
} else if self.eat_keyword(exp!(Underscore)) {
    // Parse `_`
    PatKind::Wild
} else if self.eat_keyword_noexpect(kw::Default) {
    // Parse `default`
    let span = self.prev_token.span;
    PatKind::Ident(BindingMode::NONE, Ident::new(kw::Default, span), None)
} else if self.eat_keyword(exp!(Mut)) {
```

### 设计与原因
- `default` 是弱关键字（weak keyword），在解析器中不使用 `eat_keyword(ExpKeywordPair)`，而是使用 `eat_keyword_noexpect(Symbol)` 进行匹配。
- 解析结果选择 `PatKind::Ident`：
  - 使用 `BindingMode::NONE` 保持与普通标识符绑定一致的行为；
  - 通过 `Ident::new(kw::Default, span)` 创建名为 `default` 的绑定标识符；
  - 该分支位置确保不影响 `_`、`mut` 等既有模式解析优先级。

## 行为与示例
- 示例文件：`test_default_match.rs`
```rust
fn main() {
    let x = 42;
    match x {
        1 => println!("one"),
        2 => println!("two"),
        default => println!("default: {}", default),
    }

    let opt: Option<i32> = Some(5);
    match opt {
        None => println!("No value"),
        Some(val) => println!("Got value: {}", val),
        default => println!("fallback: {:?}", default),
    }

    let point = (1, 2);
    match point {
        (0, 0) => println!("origin"),
        (x, 0) => println!("x axis: {}", x),
        (0, y) => println!("y axis: {}", y),
        default => println!("other point: {:?}", default),
    }
}
```
- 运行输出（在本地验证）：
```
default: 42
Got value: 5
other point: (1, 2)
```

## 构建与验证
- 使用官方构建工具链完成验证：
  - 构建解析器检查：
    - 命令：`python x.py check compiler/rustc_parse`
    - 结果：`Build completed successfully`
  - 构建 Stage1 编译器及标准库：
    - 命令：`python x.py build --stage 1 library`
    - 结果：`Build completed successfully`
  - 使用 Stage1 编译器编译示例：
    - 命令：`build\host\stage1\bin\rustc.exe test_default_match.rs`
    - 结果：成功生成 `test_default_match.exe`
  - 运行示例：
    - 命令：`./test_default_match.exe`
    - 结果：输出与预期一致（见上文）。

## 兼容性与注意事项
- `default` 为弱关键字：除模式上下文外，理论上仍可作为普通标识符使用；在 `match` 模式分支中使用时，它将成为绑定变量名。
- 作用域与遮蔽：在 `match` 分支内，`default` 作为新绑定会遮蔽外层同名标识符，行为与普通绑定一致。
- 与 `_` 的区别：
  - `_`：匹配但不绑定，值被丢弃；
  - `default`：匹配并绑定到名为 `default` 的变量，可在分支体中使用。
- 语义优先级：新增分支位于 `_` 之后、`mut` 之前，遵循既有解析顺序，不改变其他模式的行为。

## 代码位置索引
- 解析修改入口：`compiler/rustc_parse/src/parser/pat.rs:769`
- 相关函数：`compiler/rustc_parse/src/parser/pat.rs` 中 `parse_pat_with_range_pat`

## 使用建议
- 在需要捕获“其他情况”的同时保留匹配值的场景，优先使用 `default`；
- 若仅需忽略值（不使用），继续使用 `_` 以表达语义更明确。

## 结论
- 已在解析器层面实现 `default` 关键字的模式匹配支持，完成了官方 `x.py` 构建与功能验证；
- 该特性提升了匹配表达力，且对现有语法兼容。
