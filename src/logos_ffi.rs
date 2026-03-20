//! FFI bindings to Logos Core / logos-pipe
//!
//! This module provides Rust bindings to the logos-pipe C++ API
//! via Logos Core's C FFI interface.
//!
//! When running in a Logos module context, these calls go to the
//! actual Logos infrastructure. For testing, they can be stubbed.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};

// Opaque handle to LogosAPIClient
pub type LogosClient = *mut c_void;

#[link(name = "logos_core")]
extern "C" {
    /// Get a client for a named module
    pub fn logos_get_client(name: *const c_char) -> LogosClient;

    /// Call Q_INVOKABLE method via invokeRemoteMethod
    pub fn logos_invoke(
        client: LogosClient,
        method: *const c_char,
        arg1: *const c_char,
        arg2: *const c_char,
        arg3: *const c_char,
    ) -> *mut c_char;

    /// Free string returned by logos_invoke
    pub fn logos_free_string(s: *mut c_char);

    /// Subscribe to events
    pub fn logos_on_event(
        client: LogosClient,
        event: *const c_char,
        callback: extern "C" fn(*const c_char, *const c_char),
    );
}

/// Safe wrapper for Logos sync_module client
pub struct SyncModule {
    client: LogosClient,
}

impl SyncModule {
    /// Initialize sync_module connection
    pub fn new() -> Option<Self> {
        let name = CString::new("sync_module").ok()?;
        let client = unsafe { logos_get_client(name.as_ptr()) };
        if client.is_null() {
            None
        } else {
            Some(Self { client })
        }
    }

    /// Call a method on sync_module, returning JSON string result
    fn call(&self, method: &str, args: &[&str]) -> Option<String> {
        let method_c = CString::new(method).ok()?;

        let arg1 = args.get(0).map(|s| CString::new(*s).ok()).flatten();
        let arg2 = args.get(1).map(|s| CString::new(*s).ok()).flatten();
        let arg3 = args.get(2).map(|s| CString::new(*s).ok()).flatten();

        let result = unsafe {
            logos_invoke(
                self.client,
                method_c.as_ptr(),
                arg1.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                arg2.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
                arg3.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null()),
            )
        };

        if result.is_null() {
            return None;
        }

        let result_str = unsafe {
            let s = CStr::from_ptr(result).to_string_lossy().into_owned();
            logos_free_string(result);
            s
        };

        Some(result_str)
    }

    // === FederatedChannel API ===

    /// Add an admin to a federated channel
    pub fn federated_add_admin(&self, prefix: &str, admin_pubkey: &str) {
        let _ = self.call("federatedAddAdmin", &[prefix, admin_pubkey]);
    }

    /// Remove an admin from a federated channel
    pub fn federated_remove_admin(&self, prefix: &str, admin_pubkey: &str) {
        let _ = self.call("federatedRemoveAdmin", &[prefix, admin_pubkey]);
    }

    /// Inscribe data to a federated channel (returns inscription ID)
    pub fn federated_inscribe(&self, prefix: &str, data: &[u8]) -> Option<String> {
        let data_hex = hex::encode(data);
        self.call("federatedInscribe", &[prefix, &data_hex])
    }

    /// Start following a federated channel for updates
    pub fn federated_follow(&self, prefix: &str) {
        let _ = self.call("federatedFollow", &[prefix]);
    }

    /// Stop following a federated channel
    pub fn federated_unfollow(&self, prefix: &str) {
        let _ = self.call("federatedUnfollow", &[prefix]);
    }

    /// Get history from a federated channel (returns JSON)
    pub fn federated_get_history(
        &self,
        prefix: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> Option<String> {
        let limit_str = limit.to_string();
        match cursor {
            Some(c) => self.call("federatedGetHistory", &[prefix, c, &limit_str]),
            None => self.call("federatedGetHistory", &[prefix, "", &limit_str]),
        }
    }

    /// List admins of a federated channel (returns JSON array)
    pub fn federated_list_admins(&self, prefix: &str) -> Option<String> {
        self.call("federatedListAdmins", &[prefix])
    }

    // === ContentStore API ===

    /// Store content, return CID
    pub fn store(&self, content: &[u8]) -> Option<String> {
        let content_hex = hex::encode(content);
        self.call("store", &[&content_hex])
    }

    /// Fetch content by CID
    pub fn fetch(&self, cid: &str) -> Option<Vec<u8>> {
        let result = self.call("fetch", &[cid])?;
        hex::decode(result).ok()
    }
}

impl Drop for SyncModule {
    fn drop(&mut self) {
        // Logos Core manages client lifetime, no explicit cleanup needed
    }
}

/// Stub implementation for testing without Logos Core
pub struct SyncModuleStub {
    // In-memory storage for testing
    posts: std::collections::HashMap<String, Vec<u8>>,
    admins: std::collections::HashMap<String, Vec<String>>,
}

impl SyncModuleStub {
    pub fn new() -> Self {
        Self {
            posts: std::collections::HashMap::new(),
            admins: std::collections::HashMap::new(),
        }
    }

    pub fn federated_add_admin(&mut self, prefix: &str, admin_pubkey: &str) {
        self.admins
            .entry(prefix.to_string())
            .or_default()
            .push(admin_pubkey.to_string());
    }

    pub fn federated_inscribe(&mut self, prefix: &str, data: &[u8]) -> Option<String> {
        let id = format!("inscription-{:x}", self.posts.len());
        self.posts.insert(id.clone(), data.to_vec());
        Some(id)
    }

    pub fn federated_get_history(&self, prefix: &str) -> Option<String> {
        // Return mock JSON
        Some(format!("{{\"posts\": [], \"prefix\": \"{}\"}}", prefix))
    }
}
