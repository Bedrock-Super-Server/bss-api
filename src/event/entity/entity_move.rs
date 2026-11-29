/**
A mob a plugin added walks, falls or turns by itself.

`event.cancel()` changes nothing: the mob has moved.

Handled by [`Event::on_entity_move`](crate::prelude::Event::on_entity_move) and [`Server::on_entity_move`](crate::server::Server::on_entity_move).
*/
pub struct EntityMoveEvent {
    /// Runtime id of the mob.
    pub entity: u64,
    /// Type of the mob, such as `custom:entity`.
    pub identifier: String,
    /// X coordinate of where the mob is now.
    pub x: f32,
    /// Y coordinate of where the mob is now.
    pub y: f32,
    /// Z coordinate of where the mob is now.
    pub z: f32,
    /// Where the mob looks around, in degrees.
    pub yaw: f32,
    /// Where the mob looks up or down, in degrees.
    pub pitch: f32,
    /// Id of the world, in load order: the default world is `0`.
    pub world: u32,
}
