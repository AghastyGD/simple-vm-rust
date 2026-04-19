# Simple VM with Rust

This repository is part of the article:

**When Code Stops Being Code: Execution Is Not Always Direct**

[Read the full article](https://www.augustodomingos.dev/blog/when-code-stops-being-code-execution-is-not-always-direct)

It contains the code examples used to explore how execution changes as representation becomes less visible and more controlled.

## Versions
### v1_simple

Readable instructions, direct execution.

### v2_symbolic

Instructions lose meaning and hidden state influences behavior.

### v3_bytecode

Execution is driven by encoded bytecode and decoded at runtime.

### Run
```bash
cargo run --bin v1_simple
cargo run --bin v2_symbolic
cargo run --bin v3_bytecode
```
### Key Idea

The operations do not change.

What changes is how visible execution is.

## Context

Each version corresponds to a step in the article:

v1 shows direct and readable execution
v2 removes clarity and introduces hidden state
v3 shifts execution into encoded bytecode

The goal is not complexity, but to show how the relationship between representation and execution changes.