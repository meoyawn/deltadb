//! Evidence-backed DeltaDB core recovery in progress.
//!
//! Only verified recovered mechanisms belong here. This is not an independent
//! database design or a claim that the complete DeltaDB implementation exists.

pub mod causal;
pub mod checkpoint;
pub mod client;
pub mod codec;
pub mod collections;
pub mod delta;
pub mod filesystem;
pub mod history;
pub mod objects;
pub mod replication;
pub mod schema;
pub mod sqlite;
pub mod storage;
pub mod text;
