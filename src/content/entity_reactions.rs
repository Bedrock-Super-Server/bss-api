//! Calls the reactions of a [`CustomEntity`](crate::content::CustomEntity) when the server tells what happened to
//! one of its entities.

use std::sync::Once;

use crate::content::SpawnedEntity;
use crate::content::entity_registry::{find_value, forget_spawned, recall_hurt, remember_hurt};
use crate::registry::server;
use crate::types::Location;

/// Follows what happens to the entities, from the first kind registered.
pub(crate) fn follow_events() {
    static FOLLOWED: Once = Once::new();
    FOLLOWED.call_once(|| {
        server().on_entity_touch(|_, event| {
            if let Some(value) = find_value(event.entity, &event.identifier) {
                value.on_touch(SpawnedEntity::from_eid(event.entity), event);
            }
        });
        server().on_entity_hurt(|_, event| {
            if let Some(value) = find_value(event.entity, &event.identifier) {
                let entity = SpawnedEntity::from_eid(event.entity);
                value.on_hurt(entity, event);
                if let Some(at) = entity.get_location() {
                    remember_hurt(event.entity, at);
                }
            }
        });
        server().on_entity_killed(|_, event| {
            if let Some(value) = find_value(event.entity, &event.identifier) {
                let at = recall_hurt(event.entity).unwrap_or_default();
                value.on_death(SpawnedEntity::from_eid(event.entity), at, event);
            }
        });
        server().on_entity_despawn(|_, event| {
            if let Some(value) = find_value(event.entity_id, &event.identifier) {
                value.on_despawn(SpawnedEntity::from_eid(event.entity_id));
            }
            forget_spawned(event.entity_id);
        });
    });
}

/// Follows the moves too, once a kind asks for them: they are told many times a second.
pub(crate) fn follow_moves() {
    static FOLLOWED: Once = Once::new();
    FOLLOWED.call_once(|| {
        server().on_entity_move(|_, event| {
            if let Some(value) = find_value(event.entity, &event.identifier) {
                let world = server().entities().world(event.entity);
                let to = Location::new(event.x, event.y, event.z)
                    .facing(event.pitch, event.yaw)
                    .in_world(&world);
                value.on_move(SpawnedEntity::from_eid(event.entity), to);
            }
        });
    });
}
