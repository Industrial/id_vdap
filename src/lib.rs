//! id_vdap (binary `vdap`): a debugger for agents, an MCP server over DAP.
//!
//! The source is Voltaic on id_effect:
//! - `src/wire.vlt`, `src/dap.vlt`, `src/mcp.vlt`, `src/tools.vlt`, `src/cli.vlt`: pure decisions.
//! - `src/ports.vlt`: the capabilities: printers, the exit status, the MCP wire, adapters.
//! - `src/session.vlt`, `src/app.vlt`: the program over them, tested on in-memory ones (`src/fake.vlt`).
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! `build.rs` compiles them into `OUT_DIR`, and these `include!`s are the only Rust in the library.

// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(wire, dap, ports, tools, mcp, session, cli, app, live, fake);
