//! YOLO Board - Community board using logos-pipe
//!
//! Uses FederatedChannel for multi-writer support:
//! - Each board has a prefix (e.g., "YOLO:ethcluj-2026")
//! - Admins can post to the board
//! - Anyone can read and follow the board
//! - Content stored via ContentStore (CID-based)
//!
//! Architecture:
//! ```
//! YoloBoard (Rust)
//!     ↓ FFI
//! SyncModule (C++/Qt via Logos Core)
//!     ↓
//! logos-pipe::FederatedChannel
//!     ↓
//! Logos Blockchain (L1 inscriptions) + ContentStore (blobs)
//! ```

use crate::logos_ffi::SyncModule;
use crate::types::*;
use serde_json;
use sha2::{Digest, Sha256};

/// YOLO Community Board
pub struct YoloBoard {
    config: BoardConfig,
    sync: Option<SyncModule>,
    is_admin: bool,
    own_pubkey: String,
}

impl YoloBoard {
    /// Create or join a board
    ///
    /// # Arguments
    /// * `prefix` - Board prefix (e.g., "YOLO:ethcluj-2026")
    /// * `own_pubkey` - Your public key (for auth)
    pub fn new(prefix: &str, name: &str, description: &str, own_pubkey: &str) -> Self {
        let config = BoardConfig::new(prefix, name, description);

        Self {
            config,
            sync: SyncModule::new(),
            is_admin: false,
            own_pubkey: own_pubkey.to_string(),
        }
    }

    /// Create a stub board for testing (no Logos Core required)
    pub fn new_stub(prefix: &str, name: &str, description: &str, own_pubkey: &str) -> Self {
        let config = BoardConfig::new(prefix, name, description);

        Self {
            config,
            sync: None, // Stub mode
            is_admin: true,
            own_pubkey: own_pubkey.to_string(),
        }
    }

    /// Initialize the board (as creator)
    ///
    /// Creates the board and adds self as first admin
    pub fn init(&mut self) -> Result<(), &'static str> {
        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;

        // Add self as first admin
        sync.federated_add_admin(&self.config.prefix, &self.own_pubkey);
        self.config.admins.push(self.own_pubkey.clone());
        self.is_admin = true;

        // Start following the board
        sync.federated_follow(&self.config.prefix);

        Ok(())
    }

    /// Join an existing board
    ///
    /// Just start following for updates
    pub fn join(&self) -> Result<(), &'static str> {
        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;
        sync.federated_follow(&self.config.prefix);
        Ok(())
    }

    /// Post to the board (admin only)
    ///
    /// # Flow
    /// 1. Serialize post to JSON
    /// 2. Store in ContentStore (get CID)
    /// 3. Inscribe CID to federated channel
    pub fn post(&self, title: &str, content: &str) -> Result<String, &'static str> {
        if !self.is_admin {
            return Err("Not an admin of this board");
        }

        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;

        // Create post
        let post = Post::new(&self.own_pubkey, title, content);
        let post_bytes = post.to_bytes();

        // Store in ContentStore
        let cid = sync.store(&post_bytes).ok_or("Failed to store post")?;

        // Inscribe CID to board
        let inscription_id = sync
            .federated_inscribe(&self.config.prefix, cid.as_bytes())
            .ok_or("Failed to inscribe post")?;

        Ok(inscription_id)
    }

    /// Get recent posts
    ///
    /// Returns posts from all admins, merged by FederatedChannel
    pub fn get_posts(&self, limit: i32) -> Result<HistoryResult, &'static str> {
        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;

        let json = sync
            .federated_get_history(&self.config.prefix, None, limit)
            .ok_or("Failed to get history")?;

        // Parse JSON result
        // Expected format from logos-pipe:
        // {"inscriptions": [{"channelId": "...", "inscriptionId": "...", "data": "<hex>"}, ...],
        //  "nextCursor": {...}, "hasMore": true}

        let posts: Vec<Post> = vec![]; // TODO: Parse and fetch from ContentStore

        Ok(HistoryResult {
            posts,
            cursor: None,
            has_more: false,
        })
    }

    /// Add an admin (existing admin only)
    pub fn add_admin(&mut self, admin_pubkey: &str) -> Result<(), &'static str> {
        if !self.is_admin {
            return Err("Not an admin");
        }

        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;
        sync.federated_add_admin(&self.config.prefix, admin_pubkey);
        self.config.admins.push(admin_pubkey.to_string());

        Ok(())
    }

    /// Check if user is admin
    pub fn is_admin(&self) -> bool {
        self.is_admin
    }

    /// List board admins
    pub fn list_admins(&self) -> Result<Vec<String>, &'static str> {
        let sync = self.sync.as_ref().ok_or("Logos Core not available")?;

        let json = sync
            .federated_list_admins(&self.config.prefix)
            .ok_or("Failed to list admins")?;

        // Parse JSON array
        serde_json::from_str(&json).map_err(|_| "Invalid admin list format")
    }

    /// Derive channel ID for this board
    ///
    /// Channel ID = SHA-256("λ<prefix>:<admin_pubkey>")
    pub fn derive_channel_id(&self, admin_pubkey: &str) -> String {
        let input = format!("\u{03bb}{}:{}", self.config.prefix, admin_pubkey);
        let hash = Sha256::digest(input.as_bytes());
        hex::encode(hash)
    }

    /// Get board prefix
    pub fn prefix(&self) -> &str {
        &self.config.prefix
    }

    /// Get board name
    pub fn name(&self) -> &str {
        &self.config.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_board_creation() {
        let board = YoloBoard::new_stub(
            "YOLO:test-board",
            "Test Board",
            "A test board",
            "test_pubkey_123",
        );

        assert_eq!(board.prefix(), "YOLO:test-board");
        assert_eq!(board.name(), "Test Board");
        assert!(board.is_admin());
    }

    #[test]
    fn test_channel_derivation() {
        let board = YoloBoard::new_stub(
            "YOLO:test",
            "Test",
            "Test",
            "pk123",
        );

        let channel_id = board.derive_channel_id("admin_pk");
        assert_eq!(channel_id.len(), 64); // SHA-256 hex = 64 chars
    }
}
