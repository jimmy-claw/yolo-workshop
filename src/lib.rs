//! YOLO - Your Own Local Opinion
//! 
//! A censorship-resistant community board built on Logos infrastructure.
//! Uses logos-pipe (via Logos Core) for:
//! - Content-addressed storage (ContentStore)
//! - L1 channel inscriptions (ChannelSync)
//! - Federated multi-writer channels (FederatedChannel)
//! - Real-time P2P sync (PeerSync)

pub mod logos_ffi;
pub mod yolo_board;
pub mod types;

pub use types::*;
pub use yolo_board::YoloBoard;
