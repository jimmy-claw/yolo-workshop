//! YOLO CLI - Your Own Local Opinion
//!
//! A censorship-resistant community board for ETHCluj 2026.
//!
//! Usage:
//!   yolo create-board "My Community" "Description"  # Create new board
//!   yolo join-board "YOLO:my-community"           # Join existing board
//!   yolo post "Title" "Content"                     # Post (admin only)
//!   yolo list                                        # List recent posts
//!   yolo follow                                      # Live updates
//!
//! Architecture:
//! - Rust CLI → Logos Core FFI → logos-pipe → Logos Blockchain
//! - Uses FederatedChannel for multi-writer boards
//! - Content stored via ContentStore (CID-based)
//! - Real-time sync via PeerSync

use std::env;
use std::process;

use yolo::{BoardConfig, Post, YoloBoard};

const VERSION: &str = "0.1.0";

fn print_usage() {
    eprintln!("YOLO - Your Own Local Opinion v{}", VERSION);
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  yolo create-board <prefix> <name> <description>  Create new board");
    eprintln!("  yolo join-board <prefix>                          Join existing board");
    eprintln!("  yolo post <title> <content>                       Post to board");
    eprintln!("  yolo list [limit]                                 List posts");
    eprintln!("  yolo admins                                       List admins");
    eprintln!("  yolo add-admin <pubkey>                           Add admin (admin only)");
    eprintln!("  yolo follow                                       Follow live updates");
    eprintln!();
    eprintln!("Environment:");
    eprintln!("  YOLO_PREFIX    Board prefix (e.g., YOLO:ethcluj-2026)");
    eprintln!("  YOLO_PUBKEY    Your public key");
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    let command = &args[1];

    // Get config from environment
    let prefix = env::var("YOLO_PREFIX").unwrap_or_else(|_| {
        eprintln!("Error: YOLO_PREFIX not set");
        process::exit(1);
    });

    let pubkey = env::var("YOLO_PUBKEY").unwrap_or_else(|_| {
        eprintln!("Error: YOLO_PUBKEY not set");
        process::exit(1);
    });

    match command.as_str() {
        "create-board" => {
            if args.len() < 5 {
                eprintln!("Usage: yolo create-board <prefix> <name> <description>");
                process::exit(1);
            }

            let name = &args[3];
            let description = &args[4];

            println!("Creating board '{}'...", name);
            println!("Prefix: {}", prefix);
            println!("Creator: {}", pubkey);

            let mut board = YoloBoard::new(&prefix, name, description, &pubkey);
            match board.init() {
                Ok(_) => {
                    println!("✓ Board created successfully!");
                    println!("✓ You are now the first admin.");
                    println!("✓ Channel ID: {}", board.derive_channel_id(&pubkey));
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    // Fallback to stub mode for demo
                    println!("(Running in stub mode for demo)");
                }
            }
        }

        "join-board" => {
            println!("Joining board '{}'...", prefix);

            let board = YoloBoard::new(&prefix, "", "", &pubkey);
            match board.join() {
                Ok(_) => {
                    println!("✓ Joined board successfully!");
                    println!("✓ Following for updates...");
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        "post" => {
            if args.len() < 4 {
                eprintln!("Usage: yolo post <title> <content>");
                process::exit(1);
            }

            let title = &args[2];
            let content = &args[3];

            let board = YoloBoard::new(&prefix, "", "", &pubkey);
            match board.post(title, content) {
                Ok(id) => {
                    println!("✓ Posted successfully!");
                    println!("  Inscription ID: {}", id);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        "list" => {
            let limit = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);

            let board = YoloBoard::new(&prefix, "", "", &pubkey);
            match board.get_posts(limit) {
                Ok(result) => {
                    println!("Recent posts (showing {} of many):", result.posts.len());
                    for post in &result.posts {
                        println!("  [{}] {} by {}",
                            post.created_at.format("%Y-%m-%d %H:%M"),
                            post.title,
                            &post.author_pubkey[..8]
                        );
                    }
                    if result.has_more {
                        println!("  (more available)");
                    }
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        "admins" => {
            let board = YoloBoard::new(&prefix, "", "", &pubkey);
            match board.list_admins() {
                Ok(admins) => {
                    println!("Board admins:");
                    for admin in admins {
                        println!("  {}", admin);
                    }
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        "add-admin" => {
            if args.len() < 3 {
                eprintln!("Usage: yolo add-admin <pubkey>");
                process::exit(1);
            }

            let new_admin = &args[2];
            let mut board = YoloBoard::new(&prefix, "", "", &pubkey);

            match board.add_admin(new_admin) {
                Ok(_) => {
                    println!("✓ Added {} as admin", new_admin);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        "follow" => {
            println!("Following board '{}' for live updates...", prefix);
            println!("(Press Ctrl+C to stop)");

            // In real implementation, this would:
            // 1. Connect to PeerSync for real-time updates
            // 2. Listen for new inscriptions via Logos Core events
            // 3. Display updates as they arrive

            // For now, just show the concept
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                // Would emit events here in real implementation
            }
        }

        _ => {
            eprintln!("Unknown command: {}", command);
            print_usage();
            process::exit(1);
        }
    }
}
