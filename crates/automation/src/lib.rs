//! # photowaraq-automation
//!
//! Agent-facing automation (architecture §12):
//!
//! * [`PhotowaraqMcp`]: an MCP server (official `rmcp` SDK) exposing session,
//!   document and command tools. Headless mode drives an in-process
//!   [`photowaraq_engine::Session`]; bridge mode forwards to a running desktop
//!   app over the JSON-lines control protocol (`docs/control-protocol.md`), so
//!   agents can also inspect, screenshot and click the live UI.
//! * [`Headless`]: the synchronous session + file I/O core, shared with the CLI.
//! * [`rpc`]: a headless JSON-lines server (stdio or loopback TCP) with the
//!   control protocol's envelope, used by `photowaraq-cli serve`.
//! * [`files`]: open/save any supported format, `.pwaraq` natively.
//! * [`agent_link`] and [`live`]: plain `photowaraq-cli mcp` in the open desktop app, over the
//!   framework's agents switch and connection file (`waraq::automation::agents`).
//!
//! L6, no UI-toolkit dependencies.
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod agent_link;
pub mod app_dirs;
pub mod args;
pub mod bridge;
pub mod budgets;
pub mod files;
pub mod headless;
pub mod live;
pub mod rpc;
pub mod security;
pub mod server;
pub mod workspace;

pub use bridge::BridgeClient;
pub use headless::Headless;
pub use server::{Backend, PhotowaraqMcp};
pub use workspace::AuthorizedWorkspace;

#[cfg(all(feature = "gpu", not(target_arch = "wasm32")))]
pub mod gpu;
#[cfg(all(feature = "gpu", not(target_arch = "wasm32")))]
pub use gpu::GpuRenderer;

#[derive(Debug, thiserror::Error)]
pub enum AutomationError {
    #[error("{0}")]
    BadRequest(String),
    #[error("I/O: {0}")]
    Io(String),
    #[error(transparent)]
    Engine(#[from] photowaraq_engine::EngineError),
    #[error(transparent)]
    Import(#[from] photowaraq_io::IoError),
    #[error(transparent)]
    Format(#[from] photowaraq_format::FormatError),
    #[error("bridge: {0}")]
    Bridge(String),
    #[error("app: {0}")]
    App(String),
    #[error("{0}")]
    Other(String),
}

/// The control channel's own errors (its token files and handshake, `waraq::automation::security`).
impl From<waraq::automation::AutomationError> for AutomationError {
    fn from(e: waraq::automation::AutomationError) -> Self {
        match e {
            waraq::automation::AutomationError::BadRequest(m) => Self::BadRequest(m),
            waraq::automation::AutomationError::Io(m) => Self::Io(m),
        }
    }
}
