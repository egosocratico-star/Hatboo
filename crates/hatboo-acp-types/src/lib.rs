//! Shared Hatboo ACP wire types.
//!
//! The `_goose/*` request names, `goose_config:` candidate prefix and related
//! fields are kept for compatibility with existing ACP clients.
//!
//! These wire types keep a single source of truth for Goose's custom
//! `_goose/*` JSON-RPC methods.

pub mod custom_notifications;
pub mod custom_requests;
