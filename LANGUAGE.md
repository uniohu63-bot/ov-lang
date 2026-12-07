# OV language design and status

## Implemented
- Array literals, zero-based indexing and bounds checks.
- Standard built-ins: `len`, `str`, `type`, `number`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`.
- Lexer, parser, expression compiler and stack-bytecode VM.
- Number, string and boolean literals; variables and print statements.
- Arithmetic operators `+`, `-`, `*`, `/`, and modulo `%` with standard precedence.
- Local module imports: `import "relative/path.ov";`.
- Module paths resolve relative to the importing file.
- Each canonical module path is loaded at most once per compilation.
- Import cycles terminate by skipping an already visited module.
- Browser editor frontend: syntax highlighting, line numbers, sample snippets, copy and source download.

## Frontend limitations
- The frontend is a static source editor, not an in-browser compiler/runtime.
- Run code using the Rust-hosted `ovc` compiler.
- Syntax highlighting is lightweight and does not replace compiler diagnostics.

## Current module limitations
- Only local `.ov` source modules are supported.
- Imports do not yet provide namespaces or exported symbols.
- Function declarations are not implemented.
- No remote registry or dependency lockfile exists.
- Foreign-language libraries require explicit native/FFI bindings.

## Roadmap
- [x] Lexer, parser and basic evaluator
- [x] Stack-bytecode compiler and VM
- [x] Local OV module imports
- [x] Modulo operator
- [x] Static browser editor frontend
- [ ] Functions, lexical scopes and control flow
- [ ] Namespaces and public exports
- [ ] Package manifest, dependency resolver and lockfile
- [ ] Standard library
- [ ] Native C ABI / FFI and selected ecosystem bindings
- [ ] Static type checker and bytecode optimizer
- [ ] Native code backend
- [ ] Android release builds and resource benchmarks

Performance, memory safety and compatibility guarantees require dedicated testing.