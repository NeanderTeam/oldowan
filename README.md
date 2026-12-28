<p align="center">
  <img src="assets/oldowan-banner.jpg" alt="Oldowan banner">
</p>

# Oldowan

Your personal toolkit of single-file scripts from public GitHub Gists, pinned to a revision and verified by SHA-256 before every run.

## Install

```sh
cargo install oldowan
```

## Quick start

```sh
oldowan init
oldowan add GIST_ID --file tool.py --name mytool --runtime python3
oldowan info mytool
oldowan run mytool -- --help
```

> **Not a sandbox.** Scripts run with your user permissions. Read the source and trust it before running it.

Website: <https://oldowan.cuevaneander.tech> · Reference: <https://oldowan.cuevaneander.tech/docs.html>

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

[MIT](LICENSE)
