# OV language design

## Priorities

1. Small runtime and low idle resource use.
2. Predictable execution and clear errors.
3. Native compilation as a later milestone.
4. No GPU dependency for ordinary programs.
5. Portable builds, including Android.
6. Efficient networking without forcing a heavyweight async runtime on every program.

## Memory strategy

- Prefer value types and explicit ownership rules.
- Avoid hidden background threads and implicit heavyweight services.
- Keep allocations visible and measurable.
- Do not promise memory safety until the type and ownership model is implemented and tested.

## Performance strategy

- Start with correctness tests and reproducible benchmarks.
- Profile CPU, peak memory, allocations and startup time separately.
- Move from the prototype interpreter toward bytecode or native code after semantics are stable.
- GPU acceleration is optional and not intended for ordinary control flow or HTTP clients.

## Reliability strategy

- Define behavior before optimizing.
- Add parser, runtime, fuzz and cross-platform tests.
- Use checked error paths.
- Publish compatibility guarantees only after testing.

## Milestones

- [x] Lexer, parser and basic evaluator prototype
- [ ] Automated unit and integration tests
- [ ] Functions, scopes and control flow
- [ ] Static type checker
- [ ] Bytecode VM
- [ ] Native backend
- [ ] Standard library and HTTP client
- [ ] Android release builds and resource benchmarks
