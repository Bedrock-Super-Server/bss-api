use std::sync::Arc;

use serde::Serialize;

use crate::content::SpawnedEntity;
use crate::content::entity_spawn::{register_value, spawn_value};
use crate::event::{EntityHurtEvent, EntityKilledEvent, EntityTouchEvent};
use crate::registry::server;
use crate::server::entity::ActorFlag;
use crate::types::Location;

/**
What a [`CustomEntity`] does on its own.

The movement and the fight are the server's: a mob that walks goes around what blocks it, jumps up a block and keeps off cliffs and fire, in the edition with the mobs of the game and in the edition without.
*/
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Behavior {
    /// Never moves: not by itself, not by a hit, a piston or gravity. It ignores hits until [`SpawnedEntity::set_invulnerable`] says otherwise. What a character to talk to, a floating text or a decoration is made of.
    Fixed,
    /// Stands where it is. It can be hit and pushed, and falls if the ground goes.
    Still,
    /// Wanders, now and then looks around or at a player, and runs from what hurts it for a few seconds before it calms down.
    Passive,
    /// Stands still until the plugin orders it somewhere with [`SpawnedEntity::walk_to`], and runs from what hurts it like [`Passive`](Self::Passive). The plugin drives it, for example from a scheduled task.
    Custom,
    /// Goes for the nearest player within `range` blocks and hits for `damage` half hearts, in both editions.
    Hostile {
        /// How far, in blocks, it notices a player.
        range: f32,
        /// What one hit takes, in half hearts.
        damage: f32,
    },
}

#[derive(Serialize)]
pub(crate) struct EntityDef {
    id: String,
    width: f32,
    height: f32,
    health: f32,
    speed: f32,
    behavior: Behavior,
    appearance: String,
    unsaved: bool,
}

/**
An entity added by a plugin: a mob, or with [`Behavior::Fixed`] a character, a floating text or a decoration.

Describe it by implementing this trait. Only [`id`](Self::id) is required; every other method has a default and is yours to change.

| What | Methods | Taken from |
|---|---|---|
| the kind | `appearance`, `size`, `health`, `speed`, `behavior`, `saved`, `tracks_moves` | the first value registered or placed |
| each entity | `nametag`, `scale`, `flags`, `invulnerable`, `spawn_point` and the `on_...` reactions | the value that spawned it |

So one struct with fields makes as many different entities as wanted, of one kind.

# Reactions

The `on_...` methods are called on the value that spawned the entity. A saved entity that came back after a restart answers with the value registered for its kind.

# An entity with its place

[`place`](Self::place) does it all, from [`Plugin::register`](crate::sdk::Plugin::register). Such an entity is not saved with the world: the plugin places it at every start, and keeps it for as long as the server runs.

```
use bss_api::prelude::*;

struct MyEntity;

impl CustomEntity for MyEntity {
    fn id(&self) -> String {
        "custom:entity".into()
    }

    fn spawn_point(&self) -> Option<Location> {
        Some(Location::new(0.5, 64.0, 0.5))
    }
}

// In `Plugin::register`.
fn register() {
    MyEntity.place();
}
```

# Mobs spawned when wanted

Without a spawn point, [`register`](Self::register) the kind once and [`spawn_at`](Self::spawn_at) as many as wanted. They are saved with the world.

```
use bss_api::prelude::*;

struct MyEntity;

impl CustomEntity for MyEntity {
    fn id(&self) -> String {
        "custom:entity".into()
    }
}

// In `Plugin::register`.
fn register() {
    MyEntity.register();
}

fn spawn(at: Location) {
    MyEntity.spawn_at(at);
}
```
*/
pub trait CustomEntity: Send + Sync + 'static {
    /// Namespaced id of the entity, such as `custom:entity`. It must not be in the `minecraft` namespace.
    fn id(&self) -> String;

    /// What the players see, such as `minecraft:villager_v2`; by default what a resource pack gives [`id`](Self::id).
    fn appearance(&self) -> String {
        self.id()
    }

    /// Width and height of the mob, in blocks, at most 16 each.
    fn size(&self) -> (f32, f32) {
        (0.6, 1.8)
    }

    /// Health in half hearts, at most 10 000.
    fn health(&self) -> f32 {
        20.0
    }

    /// Walking speed in blocks a tick, at most 1: the cow of the game walks at `0.06`. The mob runs at 1.8 times it when it flees.
    fn speed(&self) -> f32 {
        0.06
    }

    /// What the mob does on its own.
    fn behavior(&self) -> Behavior {
        Behavior::Passive
    }

    /// The name shown above the entity when it spawns; none when empty. Change it later with [`SpawnedEntity::set_nametag`].
    fn nametag(&self) -> String {
        String::new()
    }

    /// The size it spawns with, where `1.0` is the normal size.
    fn scale(&self) -> f32 {
        1.0
    }

    /// The looks and states it spawns with, such as [`ActorFlag::Invisible`].
    fn flags(&self) -> Vec<ActorFlag> {
        Vec::new()
    }

    /// Whether hits do nothing to it. By default only a [`Behavior::Fixed`] one ignores them.
    fn invulnerable(&self) -> bool {
        matches!(self.behavior(), Behavior::Fixed)
    }

    /// Where [`spawn`](Self::spawn) and [`place`](Self::place) put it: the coordinates, the way it looks and the world.
    fn spawn_point(&self) -> Option<Location> {
        None
    }

    /**
    Whether it is saved with the world and comes back after a restart.

    By default one with a [`spawn_point`](Self::spawn_point) is not: the plugin spawns it at every start, and it keeps its id for as long as the server runs. A saved one may have another id once its area is loaded again.
    */
    fn saved(&self) -> bool {
        self.spawn_point().is_none()
    }

    /// Whether [`on_move`](Self::on_move) is wanted: it is called many times a second for each mob that walks.
    fn tracks_moves(&self) -> bool {
        false
    }

    /// Called once it has spawned and has its settings: the place for anything else it needs.
    fn on_spawn(&self, _entity: SpawnedEntity) {}

    /// Called when a player hits or uses it. `event.cancel()` ignores the touch.
    fn on_touch(&self, _entity: SpawnedEntity, _event: &EntityTouchEvent) {}

    /// Called when it is about to be hurt, even if it is invulnerable. The damage may be changed, or the event cancelled.
    fn on_hurt(&self, _entity: SpawnedEntity, _event: &EntityHurtEvent) {}

    /**
    Called when it dies at `at`. The loot and the experience may be changed; cancelled, it survives.

    It is no longer in its world during this call: what it was is in `self`, `at` and the event.
    */
    fn on_death(&self, _entity: SpawnedEntity, _at: Location, _event: &EntityKilledEvent) {}

    /// Called when it leaves the world, dead or removed. An area that is unloaded does not call it.
    fn on_despawn(&self, _entity: SpawnedEntity) {}

    /// Called when it has walked, fallen or turned by itself, if [`tracks_moves`](Self::tracks_moves). [`SpawnedEntity::teleport`] does not call it.
    fn on_move(&self, _entity: SpawnedEntity, _to: Location) {}

    /**
    Registers the kind, with this value to react for the ones it did not spawn itself. Call it from [`Plugin::register`](crate::sdk::Plugin::register).

    Returns whether the server took it: the id must be new, outside the `minecraft` namespace, and the numbers within their limits.
    */
    fn register(self) -> bool
    where
        Self: Sized,
    {
        register_value(Arc::new(self))
    }

    /// Makes one at its [`spawn_point`](Self::spawn_point). Returns `None` without one, and as [`spawn_at`](Self::spawn_at) does.
    fn spawn(self) -> Option<SpawnedEntity>
    where
        Self: Sized,
    {
        let at = self.spawn_point()?;
        self.spawn_at(at)
    }

    /**
    Makes one of these entities at `at`, in the world it names or else the main one, facing the way it says, and applies its settings.

    Returns `None` when the kind is not registered, a coordinate is not a number, the world is not loaded, or the server does not take it: no world is loaded yet while the plugins register, and a server with its mobs turned off only takes [`Behavior::Fixed`] ones.
    */
    fn spawn_at(self, at: Location) -> Option<SpawnedEntity>
    where
        Self: Sized,
    {
        spawn_value(Arc::new(self), at)
    }

    /**
    Registers the kind and makes this one at its [`spawn_point`](Self::spawn_point), as soon as the server has started. Call it from [`Plugin::register`](crate::sdk::Plugin::register).

    Several values of one kind may be placed. One without a spawn point is only registered.
    */
    fn place(self)
    where
        Self: Sized,
    {
        let at = self.spawn_point();
        let value: Arc<dyn CustomEntity> = Arc::new(self);
        // `false` for a kind that another value has registered: it is there all the same.
        register_value(Arc::clone(&value));
        let Some(at) = at else {
            return;
        };
        if spawn_value(Arc::clone(&value), at).is_none() {
            server().on_server_started(move |_, _| {
                spawn_value(Arc::clone(&value), at);
            });
        }
    }
}

pub(crate) fn definition(entity: &dyn CustomEntity) -> EntityDef {
    let (width, height) = entity.size();
    EntityDef {
        id: entity.id(),
        width,
        height,
        health: entity.health(),
        speed: entity.speed(),
        behavior: entity.behavior(),
        appearance: entity.appearance(),
        unsaved: !entity.saved(),
    }
}
