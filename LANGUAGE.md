# OV language design and status

## Implemented
- Lexer, parser, expression compiler and stack-bytecode VM.
- Local module imports: `import "relative/path.ov";`.
- Module paths resolve relative to the importing file.
- Each canonical module path is loaded at most once per compilation.
- Import cycles terminate by skipping an already visited module.
- Imported top-level statements are expanded at the import position.

## Current module limitations
- Only local `.ov` source modules are supported.
- Imports do not yet provide namespaces or exported symbols.
- Function declarations are not implemented.
- No remote registry or dependency lockfile exists.
- Foreign-language libraries require explicit native/FFI bindings and are not automatically compatible.

## Roadmap
- [x] Lexer, parser and basic evaluator
- [x] Stack-bytecode compiler and VM
- [x] Local OV module imports
- [ ] Functions, lexical scopes and control flow
- [ ] Namespaces and public exports
- [ ] Package manifest, dependency resolver and lockfile
- [ ] Standard library
- [ ] Native C ABI / FFI and bindings for selected ecosystems
- [ ] Static type checker and bytecode optimizer
- [ ] Native code backend
- [ ] Android release builds and resource benchmarks

Performance, memory safety and compatibility guarantees require dedicated testing.
