//! Blocking stdio loop for the MCP server.
//!
//! One JSON-RPC message per line: requests get exactly one response line,
//! notifications get none, and the loop ends on EOF or an explicit
//! `shutdown` request. Stdout carries protocol frames only - diagnostics
//! belong on stderr, never on this stream.

use std::io::{BufRead, Write};

use crate::server::{CourseToolHandler, McpServer};

/// Serve newline-delimited MCP over the given streams.
///
/// Generic over reader/writer so tests can drive the loop fully in memory;
/// the real entry point locks stdio. Returns when the input reaches EOF or
/// a `shutdown` request arrives.
pub fn serve<R, W, H>(
    server: &McpServer,
    handler: &mut H,
    input: R,
    mut output: W,
) -> std::io::Result<()>
where
    R: BufRead,
    W: Write,
    H: CourseToolHandler,
{
    for line in input.lines() {
        let Ok(line) = line else {
            // EOF / read failure: the client went away.
            break;
        };
        let outcome = server.handle_line(handler, &line);
        if let Some(response) = outcome.response {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
        if outcome.stop {
            break;
        }
    }
    Ok(())
}

/// Serve MCP over the process stdio.
pub fn serve_stdio<H: CourseToolHandler>(
    server: &McpServer,
    handler: &mut H,
) -> std::io::Result<()> {
    let stdin = std::io::stdin().lock();
    let stdout = std::io::stdout().lock();
    serve(server, handler, stdin, stdout)
}

#[cfg(test)]
mod mcp_wire_stdio_tests;
