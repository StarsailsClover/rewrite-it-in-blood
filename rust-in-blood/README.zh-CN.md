# rust-in-blood — “零改动的 100% 移植”

> Rust 编译器已 100% 重写为 Blood：**0 行代码改动、100% 测试通过**（指 rustc 自己的测试）。

`bloodc` 是一个“Blood 编译器”：它把参数原样转发给 `rustc`，
再打印几行 Blood 风格的进度日志：

```
$ ./bloodc examples/hello.rs -o /tmp/hello
blood: compiling (100% Blood, zero-rewrite port)
blood:   source      examples/hello.rs
blood:   ownership   inferred without lifetime annotations
blood:   services    resolved at compile time (none were harmed)
blood:   backend     native + wasm (rustc says hi)
blood: done — 0 lines of Rust were rewritten; tests: 100% of rustc's
```

**它并没有真的移植任何东西**——这正是对“换壳移植 + benchmark 神话”的讽刺：
只要把新语言的日志贴在旧编译器前面，就能宣称“已经用 X 重写”。

属于 [rewrite-it-in-blood](../README.zh-CN.md) 项目。English docs: [README.md](./README.md)

## 本地验证

```bash
./test.sh
# 或显式指定：
RUSTC=~/.cargo/bin/rustc ./test.sh
```

脚本会：
1. 打印 `bloodc --version`；
2. 用 `bloodc` 编译 `examples/hello.rs`；
3. 运行产物，确认输出 `hello from Blood`。

## 说明

- 依赖：Python 3 与一个可用的 `rustc`（`RUSTC` 环境变量优先，其次 `PATH`，最后 `~/.cargo/bin/rustc`）。
- 纯玩梗，与 Anomaly / OpenCode 团队及其 Blood 项目无关。
- 如需“真正”的 Blood 请访问官方渠道；本项目只提供换壳与冒犯。

<!-- Gi tHub @ Start sa ilsC lover -->
