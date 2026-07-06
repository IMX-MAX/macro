//! Outbound adapters for the MCP OAuth broker.

/// Appwrite-backed upstream OAuth provider.
pub mod appwrite;
/// Redis-backed in-flight OAuth state store.
pub mod redis;
