use crate::content::entity_registry;
use crate::error::ApiResult;
use crate::ffi::call::HostFn;
use crate::registry::server;
use crate::server::entity::{ActorFlag, Entity};
use crate::types::Location;

/**
One entity of a [`CustomEntity`](crate::content::CustomEntity) that is in a world, from [`CustomEntity::spawn_at`](crate::content::CustomEntity::spawn_at).

It is a small value to copy and keep. Once the entity is dead or removed, its methods answer `None`, `false` or [`ApiError::NotFound`](crate::error::ApiError::NotFound).

# Example

```
use bss_api::prelude::*;

fn rename(entity: SpawnedEntity) {
    let _ = entity.set_nametag("Custom");
}
```
*/
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnedEntity {
    id: u64,
}

impl SpawnedEntity {
    /// The entity an event names by its runtime id, for example to remove the one a player touched.
    pub fn from_eid(eid: u64) -> Self {
        Self { id: eid }
    }

    /// The entities of the kind `identifier` that this plugin spawned and that are still there.
    pub fn list_spawned(identifier: &str) -> Vec<Self> {
        entity_registry::list_spawned(identifier)
    }

    /// The runtime id of the entity, as events give it. A [saved](crate::content::CustomEntity::saved) one may have another once its area is loaded again.
    pub fn get_eid(&self) -> u64 {
        self.id
    }

    /// Whether the entity is in a world the server holds. A saved one whose area is not loaded is not.
    pub fn is_spawned(&self) -> bool {
        self.get_location().is_some()
    }

    /// Whether it is spawned with health left.
    pub fn is_alive(&self) -> bool {
        self.get_health().is_some_and(|(health, _)| health > 0.0)
    }

    /// The id of its kind, such as `custom:entity`, or `None` once it is gone.
    pub fn get_identifier(&self) -> Option<String> {
        self.snapshot().map(|entity| entity.identifier)
    }

    /// The name shown above it, empty when it has none, or `None` once it is gone.
    pub fn get_nametag(&self) -> Option<String> {
        self.snapshot().map(|entity| entity.nametag)
    }

    /// Its size, where `1.0` is the normal size, or `None` once it is gone.
    pub fn get_scale(&self) -> Option<f32> {
        self.snapshot().map(|entity| entity.scale)
    }

    /// Where the entity is, the way it looks and its world, or `None` once it is gone.
    pub fn get_location(&self) -> Option<Location> {
        server().entities().location(self.id)
    }

    /// The name of the world it is in, or `None` once it is gone.
    pub fn get_world(&self) -> Option<String> {
        let world = server().entities().world(self.id);
        (!world.is_empty()).then_some(world)
    }

    /// Whether `flag` is on, as the players see it.
    pub fn has_flag(&self, flag: ActorFlag) -> bool {
        server()
            .host()
            .entity_has_flag
            .is_some_and(|f| f.call((self.id, flag.bit())))
    }

    /// Whether hits do nothing to it.
    pub fn is_invulnerable(&self) -> bool {
        server()
            .host()
            .entity_is_invulnerable
            .is_some_and(|f| f.call((self.id,)))
    }

    /// Puts the entity at `to`, facing the way it says, into the world it specifies or else in its own.
    pub fn teleport(&self, to: Location) -> ApiResult<()> {
        server().entities().teleport(self.id, to)
    }

    /// Moves the entity to the loaded world named `world`, at the same coordinates.
    pub fn set_world(&self, world: &str) -> ApiResult<()> {
        server().entities().set_world(self.id, world)
    }

    /**
    Orders the entity to walk to `to` at `speed` blocks a tick, at most `1`. The angles of `to` are ignored, and a `to` in another world is refused.

    It goes around what blocks it and jumps up a block. A new order replaces the last, and what hurts it makes it run first, after which it forgets the order. Returns whether the order was given: `false` for a [`Fixed`](crate::content::Behavior::Fixed) entity, one that is not there, or a number outside its limits.
    */
    pub fn walk_to(&self, to: Location, speed: f32) -> bool {
        if !to.world.is_unspecified() && self.get_world().as_deref() != Some(to.world.as_str()) {
            return false;
        }
        server()
            .host()
            .entity_walk_to
            .is_some_and(|f| f.call((self.id, to.x, to.y, to.z, speed)))
    }

    /// Sets the name shown above the entity, which the players see change at once; at most 1024 bytes; `\n` starts a new line and `""` takes the name away.
    pub fn set_nametag(&self, nametag: &str) -> ApiResult<()> {
        server().entities().set_nametag(self.id, nametag)
    }

    /// Sets the size of the entity, where `1.0` is the normal size, at most `16`. Its hitbox follows.
    pub fn set_scale(&self, scale: f32) -> ApiResult<()> {
        server().entities().set_scale(self.id, scale)
    }

    /// Sets the width and the height of the hitbox, in blocks, at most 16 each. The scale applies to them.
    pub fn set_hitbox(&self, width: f32, height: f32) -> ApiResult<()> {
        server().entities().set_hitbox(self.id, width, height)
    }

    /// Turns a look or a state on or off, such as [`ActorFlag::Invisible`] for a text that floats on its own.
    pub fn set_flag(&self, flag: ActorFlag, value: bool) -> ApiResult<()> {
        server().entities().set_flag(self.id, flag, value)
    }

    /// Makes hits do nothing to the entity, or not. A [`Fixed`](crate::content::Behavior::Fixed) one ignores them until this says otherwise.
    pub fn set_invulnerable(&self, invulnerable: bool) -> ApiResult<()> {
        server().entities().set_invulnerable(self.id, invulnerable)
    }

    /// The health and the most health of the entity, in half hearts, or `None` once it is gone.
    pub fn get_health(&self) -> Option<(f32, f32)> {
        server().entities().health(self.id)
    }

    /// Sets the health and the most health of the entity, in half hearts. The health must be above zero: [`damage`](Self::damage) kills.
    pub fn set_health(&self, health: f32, max_health: f32) -> ApiResult<()> {
        server().entities().set_health(self.id, health, max_health)
    }

    /// Hurts the entity by `amount` half hearts, unless it is invulnerable, and answers its health left. One just hit ignores another hit for half a second.
    pub fn damage(&self, amount: f32) -> Option<f32> {
        server().entities().damage(self.id, amount)
    }

    /// Heals the entity by `amount` half hearts, up to its most health, and answers its health.
    pub fn heal(&self, amount: f32) -> Option<f32> {
        server().entities().heal(self.id, amount)
    }

    /// Takes the entity out of the world, without a death: it drops nothing.
    pub fn remove(&self) -> ApiResult<()> {
        server().entities().remove(self.id)
    }

    fn snapshot(&self) -> Option<Entity> {
        server().entities().get(self.id)
    }
}
