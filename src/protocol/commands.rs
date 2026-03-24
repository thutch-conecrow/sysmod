use std::path::Path;

use anyhow::{bail, Result};

use crate::catalog::commands::{build_meta, load_or_error, merge_meta};
use crate::catalog::types::{Protocol, save_catalog};
use crate::cli::{ListArgs, ProtocolArgs};

pub fn add(args: &ProtocolArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.protocols.contains_key(&args.id) {
        bail!("protocol {:?} already exists", args.id);
    }

    let protocol = Protocol {
        name: args.name.clone(),
        port: args.port,
        encryption: args.encryption.clone(),
        meta: build_meta(&args.meta),
    };

    catalog.protocols.insert(args.id.clone(), protocol);
    save_catalog(catalog_path, &catalog)?;
    println!("Added protocol {:?}", args.id);
    Ok(())
}

pub fn edit(args: &ProtocolArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    let Some(protocol) = catalog.protocols.get_mut(&args.id) else {
        bail!("protocol {:?} does not exist", args.id);
    };

    if let Some(ref name) = args.name {
        protocol.name = Some(name.clone());
    }
    if let Some(port) = args.port {
        protocol.port = Some(port);
    }
    if let Some(ref enc) = args.encryption {
        protocol.encryption = Some(enc.clone());
    }
    merge_meta(&mut protocol.meta, &args.meta);

    save_catalog(catalog_path, &catalog)?;
    println!("Updated protocol {:?}", args.id);
    Ok(())
}

pub fn remove(id: &str, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.protocols.remove(id).is_none() {
        bail!("protocol {id:?} does not exist");
    }

    save_catalog(catalog_path, &catalog)?;
    println!("Removed protocol {id:?}");
    Ok(())
}

pub fn list(_args: &ListArgs, catalog_path: &Path) -> Result<()> {
    let catalog = load_or_error(catalog_path)?;

    if catalog.protocols.is_empty() {
        println!("No protocols found.");
        return Ok(());
    }

    for (id, protocol) in &catalog.protocols {
        let name = protocol.name.as_deref().unwrap_or("");
        let port = protocol
            .port
            .map_or(String::new(), |p| format!(" :{p}"));
        let enc = protocol
            .encryption
            .as_ref()
            .map_or(String::new(), |e| format!(" ({e})"));
        println!("{id}{port}{enc} — {name}");
    }

    Ok(())
}
