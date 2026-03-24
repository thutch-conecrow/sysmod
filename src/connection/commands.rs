use std::path::Path;

use anyhow::{bail, Result};

use crate::catalog::commands::{build_meta, load_or_error, merge_meta};
use crate::catalog::types::{Connection, save_catalog};
use crate::cli::{ConnectionArgs, ListArgs};

pub fn add(args: &ConnectionArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.connections.contains_key(&args.id) {
        bail!("connection {:?} already exists", args.id);
    }

    let Some(ref from) = args.from else {
        bail!("--from is required when adding a connection");
    };
    let Some(ref to) = args.to else {
        bail!("--to is required when adding a connection");
    };

    let connection = Connection {
        from: from.clone(),
        to: to.clone(),
        protocol: args.protocol.clone(),
        description: args.description.clone(),
        meta: build_meta(&args.meta),
    };

    catalog.connections.insert(args.id.clone(), connection);
    save_catalog(catalog_path, &catalog)?;
    println!("Added connection {:?}", args.id);
    Ok(())
}

pub fn edit(args: &ConnectionArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    let Some(conn) = catalog.connections.get_mut(&args.id) else {
        bail!("connection {:?} does not exist", args.id);
    };

    if let Some(ref from) = args.from {
        conn.from.clone_from(from);
    }
    if let Some(ref to) = args.to {
        conn.to.clone_from(to);
    }
    if let Some(ref protocol) = args.protocol {
        conn.protocol = Some(protocol.clone());
    }
    if let Some(ref desc) = args.description {
        conn.description = Some(desc.clone());
    }
    merge_meta(&mut conn.meta, &args.meta);

    save_catalog(catalog_path, &catalog)?;
    println!("Updated connection {:?}", args.id);
    Ok(())
}

pub fn remove(id: &str, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.connections.remove(id).is_none() {
        bail!("connection {id:?} does not exist");
    }

    save_catalog(catalog_path, &catalog)?;
    println!("Removed connection {id:?}");
    Ok(())
}

pub fn list(args: &ListArgs, catalog_path: &Path) -> Result<()> {
    let catalog = load_or_error(catalog_path)?;

    let connections: Vec<_> = catalog
        .connections
        .iter()
        .filter(|(_, c)| args.from.as_ref().is_none_or(|f| c.from == *f))
        .filter(|(_, c)| args.to.as_ref().is_none_or(|f| c.to == *f))
        .filter(|(_, c)| {
            args.protocol
                .as_ref()
                .is_none_or(|f| c.protocol.as_deref() == Some(f.as_str()))
        })
        .collect();

    if connections.is_empty() {
        println!("No connections found.");
        return Ok(());
    }

    for (id, conn) in &connections {
        let desc = conn.description.as_deref().unwrap_or("");
        let proto = conn
            .protocol
            .as_ref()
            .map_or(String::new(), |p| format!(" [{p}]"));
        println!("{id}: {} -> {}{proto} — {desc}", conn.from, conn.to);
    }

    Ok(())
}
