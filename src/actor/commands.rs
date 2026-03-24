use std::path::Path;

use anyhow::{bail, Result};

use crate::catalog::commands::{build_meta, load_or_error, merge_meta};
use crate::catalog::types::{Actor, save_catalog};
use crate::cli::{ActorArgs, ListArgs};

pub fn add(args: &ActorArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.actors.contains_key(&args.id) {
        bail!("actor {:?} already exists", args.id);
    }

    let actor = Actor {
        description: args.description.clone(),
        zone: args.zone.clone(),
        actor_type: args.r#type.clone(),
        meta: build_meta(&args.meta),
    };

    catalog.actors.insert(args.id.clone(), actor);
    save_catalog(catalog_path, &catalog)?;
    println!("Added actor {:?}", args.id);
    Ok(())
}

pub fn edit(args: &ActorArgs, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    let Some(actor) = catalog.actors.get_mut(&args.id) else {
        bail!("actor {:?} does not exist", args.id);
    };

    if let Some(ref desc) = args.description {
        actor.description = Some(desc.clone());
    }
    if let Some(ref zone) = args.zone {
        actor.zone = Some(zone.clone());
    }
    if let Some(ref t) = args.r#type {
        actor.actor_type = Some(t.clone());
    }
    merge_meta(&mut actor.meta, &args.meta);

    save_catalog(catalog_path, &catalog)?;
    println!("Updated actor {:?}", args.id);
    Ok(())
}

pub fn remove(id: &str, catalog_path: &Path) -> Result<()> {
    let mut catalog = load_or_error(catalog_path)?;

    if catalog.actors.remove(id).is_none() {
        bail!("actor {id:?} does not exist");
    }

    save_catalog(catalog_path, &catalog)?;
    println!("Removed actor {id:?}");
    Ok(())
}

pub fn list(args: &ListArgs, catalog_path: &Path) -> Result<()> {
    let catalog = load_or_error(catalog_path)?;

    let actors: Vec<_> = catalog
        .actors
        .iter()
        .filter(|(_, a)| {
            args.zone
                .as_ref()
                .is_none_or(|f| a.zone.as_deref() == Some(f.as_str()))
        })
        .collect();

    if actors.is_empty() {
        println!("No actors found.");
        return Ok(());
    }

    for (id, actor) in &actors {
        let desc = actor.description.as_deref().unwrap_or("");
        let zone = actor
            .zone
            .as_ref()
            .map_or(String::new(), |z| format!(" [{z}]"));
        println!("{id}{zone} — {desc}");
    }

    Ok(())
}
