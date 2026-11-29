//! Registers and spawns the value of a [`CustomEntity`], which is kept to react for what it made.

use std::sync::Arc;

use crate::content::custom_entity::definition;
use crate::content::entity_reactions::{follow_events, follow_moves};
use crate::content::entity_registry::{register_kind, track_spawned};
use crate::content::{Behavior, CustomEntity, SpawnedEntity};
use crate::ffi::abi::FfiStr;
use crate::ffi::call::HostFn;
use crate::registry::server;
use crate::types::Location;

pub(crate) fn register_value(value: Arc<dyn CustomEntity>) -> bool {
    let Some(f) = server().host().content_register_entity else {
        return false;
    };
    let json = serde_json::to_string(&definition(value.as_ref())).unwrap_or_default();
    let taken = f.call((FfiStr::new(&json),));
    follow(value.as_ref());
    // Kept even when the server knew the kind: after a reload of the plugin it still does.
    register_kind(value);
    taken
}

pub(crate) fn spawn_value(value: Arc<dyn CustomEntity>, at: Location) -> Option<SpawnedEntity> {
    let f = server().host().entity_spawn_custom?;
    let identifier = value.id();
    let eid = f.call((FfiStr::new(&identifier), at.x, at.y, at.z));
    if eid == 0 {
        return None;
    }
    let spawned = SpawnedEntity::from_eid(eid);
    if !at.world.is_unspecified() && spawned.set_world(at.world.as_str()).is_err() {
        // It would stay in the wrong world.
        let _ = spawned.remove();
        return None;
    }
    follow(value.as_ref());
    apply_settings(value.as_ref(), spawned, at);
    track_spawned(spawned, Arc::clone(&value));
    value.on_spawn(spawned);
    Some(spawned)
}

/// Asks the server for what the reactions of this value need.
fn follow(value: &dyn CustomEntity) {
    follow_events();
    if value.tracks_moves() {
        follow_moves();
    }
}

/// Gives a new entity what its value says. One the server refuses leaves the default.
fn apply_settings(value: &dyn CustomEntity, spawned: SpawnedEntity, at: Location) {
    if (at.pitch, at.yaw) != (0.0, 0.0) {
        let _ = spawned.teleport(at);
    }
    let nametag = value.nametag();
    if !nametag.is_empty() {
        let _ = spawned.set_nametag(&nametag);
    }
    let scale = value.scale();
    if scale != 1.0 {
        let _ = spawned.set_scale(scale);
    }
    for flag in value.flags() {
        let _ = spawned.set_flag(flag, true);
    }
    let invulnerable = value.invulnerable();
    if invulnerable != matches!(value.behavior(), Behavior::Fixed) {
        let _ = spawned.set_invulnerable(invulnerable);
    }
}
