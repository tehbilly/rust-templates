# Rust Templates

This is a repository for scaffolding projects with [cargo-generate](https://github.com/cargo-generate/cargo-generate).

## Usage

If not already installed, install `cargo-generate` _(minimum version `0.23.0`)_ with:

```sh
cargo binstall cargo-generate
```

Then, invoke with:

```sh
cargo generate tehbilly/rust-templates
```

## Templates

The following sub templates are available:

- `godot` - A [gdext](https://github.com/godot-rust/gdext) project
- `simple` - A barebones single crate, usable with `--bin` or `--lib`
- `workspace` - A lib-and-bin workspace. This is just to scaffold a simple workspace, as lib+bin is easy with a standard crate.
