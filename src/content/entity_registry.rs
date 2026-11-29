//! The values that react for the entities of a plugin, and the entities it spawned.

use std::collections::BTreeMap;
use std::sync::Arc;

use parking_lot::Mutex;

use crate::content::{CustomEntity, SpawnedEntity};
use crate::types::Location;

struct Tracked {
    identifier: String,
    entity: SpawnedEntity,
    saved: bool,
    value: Arc<dyn CustomEntity>,
}

struct Kind {
    identifier: String,
    value: Arc<dyn CustomEntity>,
}

static KINDS: Mutex<Vec<Kind>> = Mutex::new(Vec::new());
static SPAWNED: Mutex<Vec<Tracked>> = Mutex::new(Vec::new());
/// Where each entity was last hurt: it is no longer in its world when its death is told.
static HURT_AT: Mutex<BTreeMap<u64, Location>> = Mutex::new(BTreeMap::new());

/// Keeps the value that reacts for the entities of a kind this plugin did not spawn since it started.
pub(crate) fn register_kind(value: Arc<dyn CustomEntity>) {
    let identifier = value.id();
    let mut kinds = KINDS.lock();
    if !kinds.iter().any(|kind| kind.identifier == identifier) {
        kinds.push(Kind { identifier, value });
    }
}

pub(crate) fn track_spawned(entity: SpawnedEntity, value: Arc<dyn CustomEntity>) {
    let (identifier, saved) = (value.id(), value.saved());
    SPAWNED.lock().push(Tracked {
        identifier,
        entity,
        saved,
        value,
    });
}

/// The value that reacts for an entity: the one that spawned it, or else the one registered for its kind.
pub(crate) fn find_value(eid: u64, identifier: &str) -> Option<Arc<dyn CustomEntity>> {
    let spawned = SPAWNED
        .lock()
        .iter()
        .find(|tracked| tracked.entity.get_eid() == eid)
        .map(|tracked| Arc::clone(&tracked.value));
    spawned.or_else(|| {
        KINDS
            .lock()
            .iter()
            .find(|kind| kind.identifier == identifier)
            .map(|kind| Arc::clone(&kind.value))
    })
}

/// The entities of a kind that are still there. One that is gone is forgotten: it never comes back under its id.
pub(crate) fn list_spawned(identifier: &str) -> Vec<SpawnedEntity> {
    let mut spawned = SPAWNED.lock();
    spawned.retain(|tracked| tracked.entity.is_spawned());
    spawned
        .iter()
        .filter(|tracked| tracked.identifier == identifier)
        .map(|tracked| tracked.entity)
        .collect()
}

pub(crate) fn forget_spawned(eid: u64) {
    SPAWNED
        .lock()
        .retain(|tracked| tracked.entity.get_eid() != eid);
    HURT_AT.lock().remove(&eid);
}

pub(crate) fn remember_hurt(eid: u64, at: Location) {
    HURT_AT.lock().insert(eid, at);
}

pub(crate) fn recall_hurt(eid: u64) -> Option<Location> {
    HURT_AT.lock().get(&eid).copied()
}

/// Removes what a reload of the plugin would otherwise spawn a second time.
pub(crate) fn remove_unsaved() {
    let spawned = std::mem::take(&mut *SPAWNED.lock());
    for tracked in spawned.iter().filter(|tracked| !tracked.saved) {
        // One that is already gone needs nothing.
        let _ = tracked.entity.remove();
    }
}
