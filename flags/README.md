# Example Crate: flags

This example extends the `args` project (that extends the `count` project), and enables users to specify a `--words/-w` flag that instructs the program to count words instead of lines. To make defining and implementing CLIs easier it introduces the `clap` crate. It also introduces integration tests to the project and the use of the `assert_cmd` and `predicates` crates to make it easier to make assertions on CLI commands and their outputs.

Build the example:

```text
cargo build --release
```

Run the example:

```text
./target/release/flags README.md ../README.md
```

Which should yield:

```test
README.md: 24 lines
../README.md: 3 lines
```

To count words run:

```text
./target/release/flags --words README.md ../README.md
```

Which should yield:

```test
README.md: 125 words
../README.md: 14 words
```

Generate and view documentation locally:

```text
cargo doc --no-deps --open
```

## Notes

At the top of `tests/integration.rs` is the following import:

```rust
use predicates::prelude::*;
```

The 'prelude' concept within the Rust community represents a set of code entities that developers intend users to import wholesale with the `*` symbol.
