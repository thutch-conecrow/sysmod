use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{bail, Result};

use super::types::{Catalog, Meta, load_catalog, save_catalog};

/// Build a Meta map from CLI key=value pairs. Returns None if empty.
pub fn build_meta(pairs: &[(String, String)]) -> Option<Meta> {
    if pairs.is_empty() {
        return None;
    }
    let map: BTreeMap<String, toml::Value> = pairs
        .iter()
        .map(|(k, v)| (k.clone(), toml::Value::String(v.clone())))
        .collect();
    Some(map)
}

/// Merge new meta pairs into existing meta. New keys override existing ones.
pub fn merge_meta(existing: &mut Option<Meta>, new_pairs: &[(String, String)]) {
    if new_pairs.is_empty() {
        return;
    }
    let meta = existing.get_or_insert_with(BTreeMap::new);
    for (k, v) in new_pairs {
        meta.insert(k.clone(), toml::Value::String(v.clone()));
    }
}

/// Load the catalog from disk, or error if init hasn't been run.
pub fn load_or_error(path: &Path) -> Result<Catalog> {
    if !path.exists() {
        bail!(
            "No catalog found at {}. Run `sysmod init` first.",
            path.display()
        );
    }
    load_catalog(path)
}

/// Initialize a new empty catalog file.
pub fn init(path: &Path) -> Result<()> {
    if path.exists() {
        bail!("Catalog already exists at {}", path.display());
    }
    let catalog = Catalog::default();
    save_catalog(path, &catalog)?;
    println!("Initialized empty catalog at {}", path.display());
    Ok(())
}

/// Validate the catalog (reference integrity checks).
pub fn validate(path: &Path) -> Result<()> {
    let catalog = load_or_error(path)?;
    let mut errors: Vec<String> = Vec::new();

    // Check zone parent references.
    for (id, zone) in &catalog.zones {
        if let Some(ref parent) = zone.parent
            && !catalog.zones.contains_key(parent)
        {
            errors.push(format!("zone {id}: parent {parent:?} does not exist"));
        }
    }

    // Check resource zone references.
    for (id, resource) in &catalog.resources {
        if let Some(ref zone) = resource.zone
            && !catalog.zones.contains_key(zone)
        {
            errors.push(format!("resource {id}: zone {zone:?} does not exist"));
        }
    }

    // Check actor zone references.
    for (id, actor) in &catalog.actors {
        if let Some(ref zone) = actor.zone
            && !catalog.zones.contains_key(zone)
        {
            errors.push(format!("actor {id}: zone {zone:?} does not exist"));
        }
    }

    // Check connection references.
    for (id, conn) in &catalog.connections {
        let from_exists = catalog.resources.contains_key(&conn.from)
            || catalog.actors.contains_key(&conn.from);
        if !from_exists {
            errors.push(format!(
                "connection {id}: from {:?} is not a known resource or actor",
                conn.from
            ));
        }

        let to_exists =
            catalog.resources.contains_key(&conn.to) || catalog.actors.contains_key(&conn.to);
        if !to_exists {
            errors.push(format!(
                "connection {id}: to {:?} is not a known resource or actor",
                conn.to
            ));
        }

        if let Some(ref protocol) = conn.protocol
            && !catalog.protocols.contains_key(protocol)
        {
            errors.push(format!(
                "connection {id}: protocol {protocol:?} does not exist"
            ));
        }
    }

    if errors.is_empty() {
        println!("Catalog is valid.");
    } else {
        for err in &errors {
            eprintln!("  {err}");
        }
        bail!("{} validation error(s) found", errors.len());
    }

    Ok(())
}
