# BREAK

<div align="center">

![BREAK](https://img.shields.io/badge/BREAK-Programming%20Language-222222?style=for-the-badge&logo=rust&logoColor=white)

**A statically typed programming language focused on performance, safety, and simplicity.**

[![Version](https://img.shields.io/badge/version-0.1.0-blue?style=flat-square)](https://github.com/po7774/BREAK/releases)
[![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
[![Language](https://img.shields.io/badge/implemented%20in-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-early%20development-yellow?style=flat-square)](https://github.com/po7774/BREAK)

</div>

---

## Overview

BREAK is an experimental general-purpose programming language designed with a focus on predictable behavior, strong typing, and memory safety.

The project is currently in its early development stage. The first release focuses on building a solid compiler frontend.

## Project Goals

- **Performance** — designed with low-level programming and efficiency in mind.
- **Memory Safety** — aiming to prevent common memory-related errors.
- **Type Safety** — static type checking and predictable type behavior.
- **Integer Safety** — controlled arithmetic and overflow handling.
- **Simplicity** — readable syntax without unnecessary complexity.
- **Control** — a balance between automatic memory management and low-level control.

## Current Status

**Version:** 0.1.0  
**Status:** Initial compiler frontend release  
**Implementation language:** Rust  
**File extension:** `.brk`

### Implemented

- [x] Lexer and tokenization
- [x] Parser and Abstract Syntax Tree (AST)
- [x] Semantic analysis
- [x] Variable declarations (`let` and `var`)
- [x] Assignment statements
- [x] Conditional statements (`if` / `else`)
- [x] `while` loops
- [x] Range-based `for` loops
- [x] Arithmetic and comparison expressions
- [x] Logical operators
- [x] Operator precedence
- [x] Structured error reporting with line and column information
- [x] Unit and integration tests

### Not Yet Implemented

- [ ] Function declarations and calls
- [ ] User-defined structures
- [ ] Arrays and tuples
- [ ] Modules and imports
- [ ] Ownership and borrowing
- [ ] Native code generation
- [ ] Executable program output

These features are part of the future development roadmap.

## Example Syntax

```rust
let x = 10
var y = 20

if x < y {
    y = y + 5
} else {
    y = y - 5
}

while x < y {
    x = x + 1
}
```

*Note: This example illustrates the language's syntax. The current frontend performs parsing and semantic analysis; it does not execute programs.*

## Architecture

BREAK currently follows a compiler frontend pipeline:

```text
Source Code
    |
    v
   Lexer
    |
    v
  Parser
    |
    v
    AST
    |
    v
Semantic Analyzer
    |
    v
Validation Result
```

### Project Structure

| Module | Responsibility |
|---|---|
| `lexer.rs` | Tokenization |
| `parser.rs` | Syntax analysis |
| `ast.rs` | Abstract Syntax Tree |
| `semantic.rs` | Semantic analysis |

## Building

BREAK is currently implemented in Rust and uses Cargo.

```bash
git clone https://github.com/po7774/BREAK.git
cd BREAK
```

Build:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

Run the frontend:

```bash
cargo run
```

## Roadmap

- [ ] Function declarations and calls
- [ ] Extended type system
- [ ] Ownership and borrowing model
- [ ] Compile-time safety guarantees
- [ ] Intermediate Representation (IR)
- [ ] Optimization pipeline
- [ ] Native code generation
- [ ] Windows x86-64 executable output
- [ ] Self-hosting compiler

The roadmap may evolve as the language develops.

## Design Philosophy

BREAK aims to combine the control and performance of systems programming languages with a clear and approachable syntax.

Safety should be built into the language itself rather than left entirely to the programmer.

The goal is not simply to create another programming language, but to understand and develop the fundamental components of a compiler and a reliable language design.

## License

BREAK is distributed under the MIT License. See [LICENSE](LICENSE) for details.

---

<div align="center">

**Built from scratch in Rust.**

[![GitHub](https://img.shields.io/badge/GitHub-po7774%2FBREAK-181717?style=flat-square&logo=github)](https://github.com/po7774/BREAK)

</div>
