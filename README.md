# rust-in-practice

Hands-on Rust practice: small, focused crates that each explore one language concept, organized as a single Cargo workspace.

## Requirements

- Rust toolchain with **edition 2024** support (Rust 1.85+)
- Cargo (ships with `rustup`)

Install via [rustup](https://rustup.rs) if needed.

## Quick start

```sh
cargo build --workspace
cargo run
cargo run -p guessing_game
```

All crates share one `Cargo.lock` and one `target/` directory at the repo root.

## Workspace layout

```
rust-in-practice/
├── Cargo.toml              root package + workspace definition
├── main.rs                 root binary (uses inventory + payments)
├── hello_cargo/            first Cargo project (number guessing)
├── guessing_game/          number guessing game
├── programming_concepts/   loops, arrays, input parsing
├── ownership/              borrowing and string slices
├── structs/                structs and impl blocks
├── enums/                  enums and match
├── shop/                   library + multiple binaries + modules
├── inventory/              library crate
├── payments/               library crate
├── advanced/               closures and iterators
└── threads/                spawning and joining threads
```

## Crates

| Crate | Kind | Concepts | Run |
|---|---|---|---|
| `rust-in-practice` (root) | bin | Path dependencies, using local library crates | `cargo run` |
| `hello_cargo` | bin | Cargo basics, `rand`, `stdin`, `match` on `Ordering`, `loop` | `cargo run -p hello_cargo` |
| `guessing_game` | bin | Same game as above, refined; `Result` handling with `match` | `cargo run -p guessing_game` |
| `programming_concepts` | bin | Arrays, `get` with `Option`, `loop` / `while` / `for`, `enumerate` | `cargo run -p programming_concepts` |
| `ownership` | bin | References, string slices, `as_bytes`, returning `&str` | `cargo run -p ownership` |
| `structs` | bin | Struct definitions, methods, associated functions, `&self` | `cargo run -p structs` |
| `enums` | bin | Enum variants, exhaustive `match` | `cargo run -p enums` |
| `shop` | lib + bins | Library crate, `pub mod`, multiple binaries in `src/bin/` | see below |
| `inventory` | lib | Public functions in a library crate | used by root |
| `payments` | lib | Public functions, `format!` | used by root |
| `advanced` | bin | Closures (borrowing, mutable, capturing), `iter().filter().map().collect()` | `cargo run -p advanced` |
| `threads` | bin | `thread::spawn`, `join`, `thread::sleep` | `cargo run -p threads` |

### Interactive crates

`hello_cargo`, `guessing_game` and `programming_concepts` read from stdin:

- **Guessing games:** enter numbers between 1 and 100 until you hit the secret number. Non-numeric input is ignored.
- **programming_concepts:** enter an array index (0–5). Out-of-bounds or non-numeric input asks again.

### shop: multiple binaries

`shop` has a library (`src/lib.rs`, `src/payment.rs`) and three binaries:

```sh
cargo run -p shop --bin shop
cargo run -p shop --bin admin
cargo run -p shop --bin report
```

### Root binary

`main.rs` combines two local libraries through path dependencies:

```toml
[dependencies]
inventory = { path = "./inventory" }
payments = { path = "./payments" }
```

```sh
$ cargo run
Apple: out of stock
Dell : Charged ₹500
```

## Common commands

| Task | Command |
|---|---|
| Build everything | `cargo build --workspace` |
| Run one crate | `cargo run -p <crate>` |
| Run a specific binary | `cargo run -p <crate> --bin <name>` |
| Type-check without building | `cargo check --workspace` |
| Lint | `cargo clippy --workspace` |
| Format | `cargo fmt --all` |
| Remove build output | `cargo clean` |

## Adding a new practice crate

```sh
cargo new <name>
cargo new --lib <name>
```

Then add it to `members` in the root `Cargo.toml`:

```toml
[workspace]
members = [..., "<name>"]
```

Every crate must be listed there so rust-analyzer indexes it (see `DECISIONS.md`).

## Known warnings

`cargo build --workspace` currently reports one warning: in `enums`, the variants `Nickel`, `Dime` and `Quarter` are never constructed (`dead_code`).

## Notes

- `advanced/advanced/` and `enums/shop/` are nested `cargo new` leftovers. They are not workspace members and are not built.
- `graft/` is an empty directory.
- `target/` is git-ignored.
