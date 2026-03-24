use std::path::Path;

use anyhow::{bail, Result};

use crate::catalog::commands::{build_meta, load_or_error, merge_meta};
use crate::catalog::types::{Resource, save_catalog};
use crate::cli::{ListArgs, ResourceArgs};

pub fn add(args: &ResourceArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.resources.contains_key(&args.id) {
        bail!("resource {:?} already exists", args.id);
    }

    let resource = Resource {
        description: args.description.clone(),
        zone: args.zone.clone(),
        resource_type: args.r#type.clone(),
        meta: build_meta(&args.meta),
    };

    catalog.resources.insert(args.id.clone(), resource);
    save_catalog(catalog_path, &catalog)?;
    println!("Added resource {:?}", args.id);
    Ok(())
}

pub fn edit(args: &ResourceArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    let Some(resource) = catalog.resources.get_mut(&args.id) else {
        bail!("resource {:?} does not exist", args.id);
    };

    if let Some(ref desc) = args.description {
        resource.description = Some(desc.clone());
    }
    if let Some(ref zone) = args.zone {
        resource.zone = Some(zone.clone());
    }
    if let Some(ref t) = args.r#type {
        resource.resource_type = Some(t.clone());
    }
    merge_meta(&mut resource.meta, &args.meta);

    save_catalog(catalog_path, &catalog)?;
    println!("Updated resource {:?}", args.id);
    Ok(())
}

pub fn remove(id: &str, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.resources.remove(id).is_none() {
        bail!("resource {id:?} does not exist");
    }

    save_catalog(catalog_path, &catalog)?;
    println!("Removed resource {id:?}");
    Ok(())
}

pub fn list(args: &ListArgs, catalog_path: &Path) -> Result<()> {
    let catalog = load_or_error(catalog_path)?;

    let resources: Vec<_> = catalog
        .resources
        .iter()
        .filter(|(_, r)| {
            args.zone
                .as_ref()
                .is_none_or(|f| r.zone.as_deref() == Some(f.as_str()))
        })
        .filter(|(_, r)| {
            args.r#type
                .as_ref()
                .is_none_or(|f| r.resource_type.as_deref() == Some(f.as_str()))
        })
        .collect();

    if resources.is_empty() {
        println!("No resources found.");
        return Ok(());
    }

    for (id, resource) in &resources {
        let desc = resource.description.as_deref().unwrap_or("");
        let zone = resource
            .zone
            .as_ref()
            .map_or(String::new(), |z| format!(" [{z}]"));
        let rtype = resource
            .resource_type
            .as_ref()
            .map_or(String::new(), |t| format!(" ({t})"));
        println!("{id}{zone}{rtype} — {desc}");
    }

    Ok(())
}
