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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt` (or interactive stdin). Supports the documented bounded integer expression/session grammar, not general Atto compilation or actors. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
