# OV

OV is an experimental programming language with `.ov` source files. It includes a Rust-hosted lexer, parser, stack-bytecode compiler, bytecode VM, and a local module importer.

## Current features
- Numbers, strings, booleans, variables, arithmetic and print
- Stack-bytecode compilation and VM execution
- Local `.ov` module imports using paths relative to the importing file
- Duplicate module imports are loaded once; circular import re-entry is safely skipped
- Bytecode listing with `ovc bytecode`
- Runtime errors for undefined variables, type mismatches and division by zero

## Module example

`main.ov`:
```ov
import "math_utils.ov";
print(double(21));
```

Note: module imports currently include top-level statements in order. Function declarations and exported names are not implemented yet, so this example documents the intended future API, not syntax supported by the current compiler. For now, imported files can contain executable top-level `let` and `print` statements.

## Build and run
```sh
cargo build --release
./target/release/ovc run examples/main.ov
./target/release/ovc check examples/main.ov
./target/release/ovc bytecode examples/main.ov
```

## Library compatibility
The current importer supports local OV source modules only. It does not load Python, Rust, C, JavaScript, or other ecosystems' packages. Native bindings and a package manager are future milestones.

OV is experimental. Native machine-code compilation, a static type checker, and performance superiority over other languages are not currently claimed.
