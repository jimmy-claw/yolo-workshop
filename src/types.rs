//! YOLO type definitions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A YOLO board post
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Post {
    pub id: Uuid,
    pub author_pubkey: String,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub votes: i64,
    pub parent_id: Option<Uuid>, // For replies/comments
}

impl Post {
    pub fn new(author_pubkey: &str, title: &str, content: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            author_pubkey: author_pubkey.to_string(),
            title: title.to_string(),
            content: content.to_string(),
            created_at: Utc::now(),
            updated_at: None,
            votes: 0,
            parent_id: None,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}

/// Vote on a post
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vote {
    pub post_id: Uuid,
    pub voter_pubkey: String,
    pub direction: VoteDirection,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VoteDirection {
    Up,
    Down,
}

/// Board configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardConfig {
    pub prefix: String, // e.g., "YOLO:community-board-abc123"
    pub name: String,
    pub description: String,
    pub admins: Vec<String>, // List of admin pubkeys
    pub created_at: DateTime<Utc>,
}

impl BoardConfig {
    pub fn new(prefix: &str, name: &str, description: &str) -> Self {
        Self {
            prefix: prefix.to_string(),
            name: name.to_string(),
            description: description.to_string(),
            admins: vec![], // Creator added as first admin
            created_at: Utc::now(),
        }
    }
}

/// Result of a history query
#[derive(Debug, Clone)]
pub struct HistoryResult {
    pub posts: Vec<Post>,
    pub cursor: Option<String>,
    pub has_more: bool,
}
