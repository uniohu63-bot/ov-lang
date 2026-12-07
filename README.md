# OV

OV is an experimental programming language with `.ov` source files. It includes a Rust-hosted lexer, parser, stack-bytecode compiler, bytecode VM, local module importer, and a static browser editor frontend.

## Current features
- Numbers, strings, booleans, variables, arrays, arithmetic and `print(...)`
- Array literals and zero-based indexing, e.g. `let values = [4, 8, 15]; print(values[1]);`
- Standard built-ins: `len`, `str`, `type`, `number`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`
- Arithmetic operators: `+`, `-`, `*`, `/`, and modulo `%`
- Stack-bytecode compilation and VM execution
- Local `.ov` module imports using paths relative to the importing file
- Duplicate module imports are loaded once; circular import re-entry is skipped
- Bytecode listing with `ovc bytecode`
- Runtime errors for undefined variables, type mismatches, division by zero and modulo by zero
- Browser editor in `frontend/index.html`: syntax-colored source view, line numbers, sample snippets, copy and `.ov` download

## Browser editor
Open `frontend/index.html` in a modern browser, or publish the `frontend/` directory as a static site. It is an editor frontend only; it does not claim to execute OV in the browser. Use the real compiler to run code.

## Build and run
```sh
cargo build --release
./target/release/ovc run examples/main.ov
./target/release/ovc check examples/main.ov
./target/release/ovc bytecode examples/main.ov
```

## Module example
```ov
import "greeting.ov";
let answer = 6 * 7;
print(answer);
```

Imports currently expand top-level statements in order. Function declarations and exported names are not implemented yet.

## Library compatibility
The importer supports local OV source modules only. Python, Rust, C, JavaScript, and other ecosystems' packages require explicit bindings or interoperability layers; they are not automatically compatible.

OV is experimental. Native machine-code compilation, a static type checker, and performance superiority over other languages are not claimed.