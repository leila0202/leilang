# LeiLang Compiler

A native compiler for my own **LeiLang** programming language (`.lei`), built from scratch in Rust. This compiler bypasses intermediate representations like LLVM or C to emit native Windows x86-64 assembly (NASM) with zero C runtime dependencies (`-nostdlib`, linking only against Windows' built-in `kernel32.dll`).

## Project Roadmap

* **[x] Lexer:**
  * Tokenizes keywords (`int`, `float`, `if`, `while`, `for`, `return`, `char`, `string`), identifiers, integer literals, basic operators, Parens, Braces, Quotes and newlines with `row:col` tracking and lexical error diagnostics.
* **[x] Parser:**
  * Builds an AST supporting void `return`, `return <int>` and `return <int +/- int>` statements with syntax error recovery.
* **[x] Code Generation:**
  * Emits standalone Windows x64 NASM assembly (`-nostdlib`, exiting cleanly via `ExitProcess` from `kernel32.dll`).
* **[ ] Assembler & Linker Integration:**
  * Routes generated `.asm` files into `build/` (done); next step is automating `nasm` and `ld` / `gcc -nostdlib` execution directly inside the compiler to produce `.exe` binaries automatically.
* **[x] Testing:**
  * Custom stage-agnostic snapshot test suite (`lexer`, `parser`, `codegen`, `all`) supporting `-u` snapshot updates and test filtering.

## Architecture

To maximize the educational value of building a compiler, this project is designed and implemented completely by hand, avoiding external compiler-generation tools or lexer frameworks.

### Core Compilation Pipeline

```text
Source (.lei) -> Lexer (Tokens) -> Parser (AST) -> Codegen (x86-64 NASM)
```

## Development Environment

- **Language**: Rust
- **IDE**: Visual Studio Code
- **Extensions**: Rust profile with `rust-analyzer` and `clippy`

## Getting Started

### Prerequisites

* **Rust:** Latest stable toolchain (`cargo` and `rustc`) (if you want to compile it from source)
* **NASM:** Netwide Assembler (`nasm`) for assembling `win64` object files
* **Linker:** MSYS2 UCRT64 (`ld` or `gcc` with `-nostdlib`) for linking against `kernel32.dll`

### Building from Source

```bash
git clone https://github.com/leila0202/leilang.git
cd leilang
cargo build --release
```

### Running the Compiler

To compile a `.lei` source file, place your code in a `.lei` file and run the compiler via Cargo or directly via the executable:

Via Cargo:

```bash
cargo run -- <filepath.lei> [-o <output>]
```

Or using the compiled executable directly:

```bash
./target/release/leilang.exe <filepath.lei> [-o <output>]
```

*(Currently generates x86-64 NASM assembly in `build/`, ready to be assembled with `nasm -f win64` and linked with `gcc -nostdlib ... -lkernel32`.)*

### Running Tests

Run the full snapshot test suite across all stages (`lexer`, `parser`, `codegen`):

```bash
cargo test
```

Run a specific stage, filter by test name, or update `.expected` snapshots:

```bash
cargo test -- -s parser
cargo test -- minimal
cargo test -- -s codegen -u
cargo test -- -u filename
```



