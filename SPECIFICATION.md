# BREAK — Language Specification

**Version:** 0.1.0  
**Status:** Initial compiler frontend release  
**File extension:** `.brk`

---

## 1. General Concept

BREAK is a general-purpose, statically typed programming language designed with a focus on performance, safety, and simplicity.

### Main Goals

- High performance comparable to C++ and Rust.
- Simple and readable syntax.
- Automatic memory and resource management where possible.
- Manual low-level control when needed.
- Memory safety.
- Static type checking.
- Native compilation into executable files.

### Primary Applications

- System programming.
- Compilers and developer tools.
- General-purpose software.

BREAK is currently in its initial development stage. Version 0.1.0 implements the core compiler frontend.

---

## 2. Implemented Features (0.1.0)

Version 0.1.0 includes the following components:

### Lexer

- Tokenization of source code.
- Recognition of keywords and identifiers.
- Integer, floating-point, string, and boolean literals.
- Arithmetic and comparison operators.
- Logical operators.
- Parentheses and code block delimiters.
- Newline and semicolon tokens.
- Lexical error detection with line and column information.

### Parser and AST

- Parsing of variable declarations.
- Parsing of assignments.
- Parsing of arithmetic expressions.
- Operator precedence.
- Logical expressions.
- Comparison expressions.
- Code blocks.
- Conditional statements.
- Loops and range-based iteration.

### Semantic Analyzer

- Static type checking.
- Variable declaration tracking.
- Variable mutability checking.
- Variable scope handling.
- Detection of undeclared variables.
- Detection of invalid assignments.
- Detection of incompatible types.

### Error Handling

The compiler frontend reports errors with source locations.

Errors are separated into structured categories:

- Lexer errors.
- Parser errors.
- Semantic errors.

### Testing

The project includes unit tests and integration tests covering the compiler frontend.

---

## 3. Syntax

BREAK uses a syntax combining simplicity with explicit structure.

### Variables

```break
let name = "BREAK"
var counter = 0

counter = counter + 1
```

- `let` declares an immutable variable.
- `var` declares a mutable variable.

### Conditional Statements

```break
if counter > 0 {
    let result = true
} else {
    let result = false
}
```

### While Loops

```break
var counter = 0

while counter < 10 {
    counter = counter + 1
}
```

### Range-Based For Loops

```break
for i in 0..10 {
    let value = i
}
```

### Expressions

BREAK supports:

- Arithmetic operations: `+`, `-`, `*`, `/`.
- Comparison operations: `==`, `!=`, `<`, `>`, `<=`, `>=`.
- Logical operations: `&&`, `||`.
- Unary negation.
- Parenthesized expressions.

### Statement Termination

Statements can be separated by newlines or semicolons.

The exact grammar and newline-handling rules may evolve in future versions.

### Current Limitations

The following syntax is not implemented in version 0.1.0:

- Function declarations.
- Function calls.
- User-defined structures.
- Arrays and tuples.
- Modules and imports.

---

## 4. Type System

BREAK uses static typing with contextual type inference.

The current semantic analyzer recognizes these primitive type categories:

- Integer.
- Float.
- Boolean.
- String.

Variable types are inferred from their initial values.

### Planned Type System

The planned primitive types include:

- Signed integers: `i8`, `i16`, `i32`, `i64`.
- Unsigned integers: `u8`, `u16`, `u32`, `u64`.
- Floating-point: `f32`, `f64`.
- `bool`, `char`, `str`.

Planned type-system features:

- Checked integer overflow.
- Automatic safe conversions.
- Explicit conversions when safety cannot be established.
- More advanced type inference.

Exact conversion and inference rules are not finalized.

---

## 5. Memory Management

BREAK aims to combine automatic memory management with manual low-level control.

### Planned Concepts

- Static lifetime and ownership analysis.
- RAII.
- Borrowing and references.
- Shared ownership through ARC when necessary.
- Weak references.
- Explicit `unsafe` operations for low-level programming.

The exact memory model and its rules are not yet implemented or finalized.

---

## 6. Compilation

BREAK targets native compilation.

### Initial Target

- Operating System: Windows 10/11.
- Architecture: x86-64.
- Executable format: PE32+ (`.exe`).

### Current Compilation Pipeline

```text
Source Code
    |
    v
Lexer
    |
    v
Tokens
    |
    v
Parser
    |
    v
AST
    |
    v
Semantic Analysis
    |
    v
Compilation Result
```

Version 0.1.0 implements the compiler frontend. It analyzes source code but does not yet generate executable files or execute programs.

### Planned Compilation Pipeline

```text
Source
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
Semantic Analysis
   |
   v
Intermediate Representation
   |
   v
Optimization
   |
   v
Backend
   |
   v
Native Executable
```

### Development Strategy

1. Implement the initial compiler in Rust.
2. Develop an intermediate representation and temporary execution environment.
3. Build a native backend.
4. Rewrite the compiler in BREAK.
5. Achieve self-hosting.

LLVM is not planned as the final code-generation backend.

---

## 7. Compiler Architecture

### Implemented Components

- Lexer.
- Parser.
- Abstract Syntax Tree (AST).
- Semantic Analyzer.
- Error handling.
- Unit and integration tests.

### Planned Components

- Advanced Type System.
- Memory Management.
- Intermediate Representation.
- Optimizer.
- Native Backend.
- Standard Library.

All major compiler components are intended to be developed as part of BREAK.

---

## 8. Future Features

Planned features include:

- Functions and function calls.
- Structures.
- Arrays and tuples.
- Generics.
- Modules and imports.
- Standard library.
- Advanced type inference.
- Ownership and borrowing.
- Low-level memory operations.
- Native code generation.
- Self-hosting compiler.

These features are planned and are not part of version 0.1.0 unless explicitly stated otherwise.

---

## 9. Open Design Questions

The following areas require further specification:

- Exact syntax and grammar.
- Newline and semicolon handling.
- Ownership and borrowing rules.
- ARC and cycle handling.
- Type conversions and inference.
- Error handling.
- Module system.
- Runtime and standard library.
- Target ABI and linking strategy.
- Native code generation details.
- Concurrency and thread safety.

---

## 10. Version History

### 0.1.0 — Initial Compiler Frontend

Initial implementation of the BREAK language frontend.

Includes:

- Lexer.
- Parser.
- AST.
- Semantic Analyzer.
- Variable declarations and assignments.
- Expressions and operator precedence.
- Conditional statements.
- Loops and range-based iteration.
- Structured error reporting.
- Unit and integration tests.

**Version 0.1.0 establishes the foundation for future BREAK compiler development.**