use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "sysmod", about = "Catalog-first architecture description tool")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Path to catalog file (default: sysmod.toml)
    #[arg(long, global = true)]
    pub catalog: Option<String>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Initialize a new catalog
    Init,

    /// Validate the catalog
    Validate,

    /// Manage zones
    #[command(subcommand)]
    Zone(EntityCommand<ZoneArgs>),

    /// Manage resources
    #[command(subcommand)]
    Resource(EntityCommand<ResourceArgs>),

    /// Manage actors
    #[command(subcommand)]
    Actor(EntityCommand<ActorArgs>),

    /// Manage connections
    #[command(subcommand)]
    Connection(EntityCommand<ConnectionArgs>),

    /// Manage protocols
    #[command(subcommand)]
    Protocol(EntityCommand<ProtocolArgs>),
}

/// Generic CRUD subcommands for an entity type.
#[derive(Subcommand)]
pub enum EntityCommand<A: clap::Args> {
    /// Add a new entity
    Add(A),
    /// Edit an existing entity
    Edit(A),
    /// Remove an entity
    Remove(RemoveArgs),
    /// List entities
    List(ListArgs),
}

// ── Shared args ──────────────────────────────────────────────────────────────

/// Repeatable `--meta key=value` pairs.
fn parse_meta(s: &str) -> Result<(String, String), String> {
    let Some((key, value)) = s.split_once('=') else {
        return Err(format!("expected key=value, got {s:?}"));
    };
    Ok((key.to_string(), value.to_string()))
}

#[derive(Parser)]
pub struct RemoveArgs {
    /// Entity ID
    pub id: String,
}

#[derive(Parser)]
pub struct ListArgs {
    /// Filter by zone
    #[arg(long)]
    pub zone: Option<String>,

    /// Filter by type
    #[arg(long, rename_all = "kebab-case")]
    pub r#type: Option<String>,

    /// Filter by source (connections)
    #[arg(long)]
    pub from: Option<String>,

    /// Filter by target (connections)
    #[arg(long)]
    pub to: Option<String>,

    /// Filter by protocol (connections)
    #[arg(long)]
    pub protocol: Option<String>,

    /// Filter by parent (zones)
    #[arg(long)]
    pub parent: Option<String>,
}

// ── Per-entity args ──────────────────────────────────────────────────────────

#[derive(Parser)]
pub struct ZoneArgs {
    /// Zone ID
    pub id: String,

    /// Description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Parent zone ID
    #[arg(short, long)]
    pub parent: Option<String>,

    /// Metadata key=value pairs
    #[arg(long = "meta", value_parser = parse_meta)]
    pub meta: Vec<(String, String)>,
}

#[derive(Parser)]
pub struct ResourceArgs {
    /// Resource ID
    pub id: String,

    /// Description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Zone ID
    #[arg(short, long)]
    pub zone: Option<String>,

    /// Trait type
    #[arg(short, long, rename_all = "kebab-case")]
    pub r#type: Option<String>,

    /// Metadata key=value pairs
    #[arg(long = "meta", value_parser = parse_meta)]
    pub meta: Vec<(String, String)>,
}

#[derive(Parser)]
pub struct ActorArgs {
    /// Actor ID
    pub id: String,

    /// Description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Zone ID
    #[arg(short, long)]
    pub zone: Option<String>,

    /// Trait type
    #[arg(short, long, rename_all = "kebab-case")]
    pub r#type: Option<String>,

    /// Metadata key=value pairs
    #[arg(long = "meta", value_parser = parse_meta)]
    pub meta: Vec<(String, String)>,
}

#[derive(Parser)]
pub struct ConnectionArgs {
    /// Connection ID
    pub id: String,

    /// Source entity ID
    #[arg(long)]
    pub from: Option<String>,

    /// Target entity ID
    #[arg(long)]
    pub to: Option<String>,

    /// Protocol ID
    #[arg(short, long)]
    pub protocol: Option<String>,

    /// Description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Metadata key=value pairs
    #[arg(long = "meta", value_parser = parse_meta)]
    pub meta: Vec<(String, String)>,
}

#[derive(Parser)]
pub struct ProtocolArgs {
    /// Protocol ID
    pub id: String,

    /// Protocol display name
    #[arg(short, long)]
    pub name: Option<String>,

    /// Port number
    #[arg(short, long)]
    pub port: Option<u16>,

    /// Encryption type (e.g. tls, none)
    #[arg(short, long)]
    pub encryption: Option<String>,

    /// Metadata key=value pairs
    #[arg(long = "meta", value_parser = parse_meta)]
    pub meta: Vec<(String, String)>,
}
