# id_vdap

A debugger for agents: an MCP server on stdio that drives debug adapters over the
Debug Adapter Protocol. `lldb-dap` debugs Rust and C; `voltaic dap` (Voltaic 3.1)
puts breakpoints and frames on `.vlt` lines. Every stop is told in a few lines:
the reason, `file:line`, the top 3 frames and frame 0's locals, values clipped.

## Use

```sh
vdap            # the MCP server on stdio (also: vdap mcp)
vdap --version
```

As an MCP server: `{"command": "vdap", "args": ["mcp"]}`.

| Tool | Arguments | What |
|------|-----------|------|
| `launch` | `program`, `args?`, `cwd?`, `adapter?`, `breaks?`, `wait?` | Start under the debugger; with `breaks` (`FILE:LINE` or `FILE:LINE if COND`) run to the first, else stop at entry |
| `attach` | `pid`, `adapter?`, `breaks?`, `wait?` | Attach to a running process |
| `break` | `file`, `line`, `condition?` | One more breakpoint |
| `continue` / `pause` | `wait?` | Run to the next stop / interrupt |
| `step` | `how` (`over`, `in`, `out`) | Step; answers the stop |
| `stack` | `depth?` | Frames; runs of std/libc frames fold into one line |
| `vars` | `frame?`, `depth?` | Locals, `depth` levels of fields |
| `eval` | `expr`, `frame?` | An expression in a frame |
| `stop` | | Kill the debuggee, end the adapter |

Every tool but `launch` and `attach` takes `session?` (default: the latest).
The adapter is picked by file type (`voltaic` when a breakpoint is in a `.vlt`
file, else `lldb`); `adapter` overrides it with `lldb`, `voltaic` or a path.

```text
session s1 (lldb-dap, scope MemoryMax=4G)
break sum.rs:9
stopped (breakpoint 1.1) at sum.rs:9 in sum::add, thread 1783220
#0 sum::add at sum.rs:9
#1 sum::main at sum.rs:15
#2 (runtime)
locals:
  a: long = 2
  b: long = 3
```

The adapter runs in its own process group, inside `systemd-run --user --scope
-p MemoryMax=4G` when a user manager is there (`VDAP_SCOPE=0` turns that off);
the debuggee is its child. Stopping a session, or closing the server's stdin,
kills the group.

With Nix: `nix run github:Industrial/id_vdap`. With cargo: `cargo install id_vdap`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
