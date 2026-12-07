# OV language design and status

## Current implementation
- Rust-hosted lexer and parser for literals, variables, arithmetic, and print statements.
- Stack-bytecode compiler with constant, load/store, arithmetic, print, pop, and halt instructions.
- Bytecode virtual machine with runtime checks for missing variables, invalid operand types, and division by zero.
- `ovc run` compiles source into bytecode in memory and executes it.
- `ovc bytecode` prints a readable instruction listing. It is currently a diagnostic listing, not a serialized executable format.

## Design priorities
1. Keep the runtime small and avoid mandatory GPU use.
2. Prefer predictable behavior and explicit errors.
3. Measure startup time, CPU, peak memory, and allocations independently.
4. Define semantics and tests before optimization.
5. Support portable builds, including Android, after CI validation.

## Roadmap
- [x] Lexer, parser, basic evaluator prototype
- [x] Stack-bytecode compiler and VM for current language subset
- [ ] Persisted, versioned bytecode format and loader
- [ ] Automated integration and fuzz testing
- [ ] Functions, lexical scopes, and control flow
- [ ] Static type checker
- [ ] Bytecode optimizer
- [ ] Native code backend
- [ ] Standard library and HTTP client
- [ ] Android release builds and resource benchmarks

OV does not yet guarantee memory safety, native compilation, or performance superiority over other languages.
