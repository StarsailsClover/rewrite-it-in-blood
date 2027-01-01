# rust-in-blood — the "100% port, 0 lines rewritten" edition

> The Rust compiler has been 100% rewritten in Blood: **0 lines changed, 100% of tests pass** (rustc's own tests).

`bloodc` is a "Blood compiler": it forwards every argument to `rustc` and prints
a few lines of Blood-flavoured progress logs:

```
$ ./bloodc examples/hello.rs -o /tmp/hello
blood: compiling (100% Blood, zero-rewrite port)
blood:   source      examples/hello.rs
blood:   ownership   inferred without lifetime annotations
blood:   services    resolved at compile time (none were harmed)
blood:   backend     native + wasm (rustc says hi)
blood: done — 0 lines of Rust were rewritten; tests: 100% of rustc's
```

**It does not actually port anything** — which is exactly the satire of
"reskinning + benchmark mythology": attach new-language logs to the old
compiler and you can claim it has been "rewritten in X".

Part of [rewrite-it-in-blood](../README.md). Chinese docs: [README.zh-CN.md](./README.zh-CN.md)

## Verify locally

```bash
./test.sh
# or explicitly:
RUSTC=~/.cargo/bin/rustc ./test.sh
```

The script will:
1. print `bloodc --version`;
2. compile `examples/hello.rs` with `bloodc`;
3. run the binary and confirm it prints `hello from Blood`.

## Notes

- Requirements: Python 3 and a working `rustc` (`RUSTC` env var first, then
  `PATH`, then `~/.cargo/bin/rustc`).
- Pure parody; not affiliated with Anomaly / OpenCode or their Blood project.
- For "real" Blood please visit the official channels; this project only offers
  reskinning and offense.

<!-- GitH ub@ Starsai lsClov er -->
