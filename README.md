# Evaluate integer expressions with session bindings

Evaluate successive integer expressions and retain named values for later lines. Supports parentheses, unary minus, addition, subtraction and multiplication with checked arithmetic.

## Input

Use one expression per line or `let NAME = EXPRESSION`. Names use ASCII letters, digits or underscore and cannot start with a digit.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
base = 7
scaled = 21
-44
```

Start without redirection to evaluate lines as they are entered. A malformed expression ends the session with an error.

Run the tests with `cargo test --locked`.

## Current scope

This pass implements a small expression evaluator. Atto compiler integration, types, actor execution and line editing are future work.

## Input limits

Each input record is limited to 4096 bytes.
