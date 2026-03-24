use std::path::Path;

use anyhow::{bail, Result};

use crate::catalog::commands::{build_meta, load_or_error, merge_meta};
use crate::catalog::types::{Zone, save_catalog};
use crate::cli::{ListArgs, ZoneArgs};

pub fn add(args: &ZoneArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.zones.contains_key(&args.id) {
        bail!("zone {:?} already exists", args.id);
    }

    let zone = Zone {
        description: args.description.clone(),
        parent: args.parent.clone(),
        meta: build_meta(&args.meta),
    };

    catalog.zones.insert(args.id.clone(), zone);
    save_catalog(catalog_path, &catalog)?;
    println!("Added zone {:?}", args.id);
    Ok(())
}

pub fn edit(args: &ZoneArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    let Some(zone) = catalog.zones.get_mut(&args.id) else {
        bail!("zone {:?} does not exist", args.id);
    };

    if let Some(ref desc) = args.description {
        zone.description = Some(desc.clone());
    }
    if let Some(ref parent) = args.parent {
        zone.parent = Some(parent.clone());
    }
    merge_meta(&mut zone.meta, &args.meta);

    save_catalog(catalog_path, &catalog)?;
    println!("Updated zone {:?}", args.id);
    Ok(())
}

pub fn remove(id: &str, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.zones.remove(id).is_none() {
        bail!("zone {id:?} does not exist");
    }

    save_catalog(catalog_path, &catalog)?;
    println!("Removed zone {id:?}");
    Ok(())
}

pub fn list(args: &ListArgs, catalog_path: &Path) -> Result<()> {
    let catalog = load_or_error(catalog_path)?;

    let zones: Vec<_> = catalog
        .zones
        .iter()
        .filter(|(_, z)| {
            args.parent
                .as_ref()
                .is_none_or(|f| z.parent.as_deref() == Some(f.as_str()))
        })
        .collect();

    if zones.is_empty() {
        println!("No zones found.");
        return Ok(());
    }

    for (id, zone) in &zones {
        let desc = zone.description.as_deref().unwrap_or("");
        let parent = zone
            .parent
            .as_ref()
            .map_or(String::new(), |p| format!(" (parent: {p})"));
        println!("{id}{parent} — {desc}");
    }

    Ok(())
}
