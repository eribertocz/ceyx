# Ceyx

Ceyx is the module of the platform where people read and build dashboards. Every aggregated
figure comes from Accipiter, with a receipt Ceyx verified before showing it: exact, or an
error. The few figures Ceyx derives from them are marked as calculated in Ceyx. Ceyx defines no
metrics of its own and stores no results.

## Status

Ceyx is under development and not ready for use. The specification is in
[`spec/`](spec/README.md); each version is built from it, one issue at a time.

## Build

You need Rust (the version of `rust-toolchain.toml`, which `rustup` installs by itself). From a
clone of the repository:

```sh
cargo build --locked --release -p ceyx
```

The executable is `target/release/ceyx`.

## Check a configuration

`ceyx check` reads a configuration and its secrets and prints one line per step, ending with
`passed` or `failed`; it writes nothing. `ceyx schema` prints the schema the configuration
follows.

```sh
./target/release/ceyx schema
./target/release/ceyx check --config ceyx.toml
```

Without `--config`, the path is read from the environment variable `CEYX_CONFIG`.

## Contribute

The checks of `just check` run locally with [`just`](https://github.com/casey/just),
Python 3, Node.js and `cargo-deny`:

```sh
just check
```

How work is organized is in [`AGENTS.md`](AGENTS.md). To report a vulnerability, see
[`SECURITY.md`](SECURITY.md).

## License

Apache License 2.0, in [`LICENSE`](LICENSE).
