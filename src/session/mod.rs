//! The network session of a client: the connection itself, which a plugin can end at once at any
//! step of a login or of a game.

use crate::ffi::abi::FfiStr;
use crate::ffi::host::HostApi;
use crate::server::ffi_string;

/**
A network session, the connection a client talks to the server through.

It exists from the moment the connection is accepted, before the client has said who it is, so a
plugin can end it during a login, where no [`Player`](crate::player::Player) exists yet. Get one
from [`LoginEvent::session`](crate::event::LoginEvent::session), from
[`Player::session`](crate::player::Player::session), or from [`Server::session`](crate::server::Server::session)
and [`Server::sessions`](crate::server::Server::sessions) with the id.

```
# use bss_api::prelude::*;
fn drop_anonymous_sessions(server: &Server) {
    for session in server.sessions() {
        if session.name().is_empty() {
            session.disconnect("§cLog in first");
        }
    }
}
```
*/
#[derive(Clone, Copy)]
pub struct Session {
    id: u64,
    host: &'static HostApi,
}

impl Session {
    pub(crate) fn new(id: u64, host: &'static HostApi) -> Self {
        Self { id, host }
    }

    /// The id of the session, unique while the server runs.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Whether the connection is still open.
    pub fn exists(&self) -> bool {
        host_call!(self.host, session_exists(self.id)).unwrap_or(false)
    }

    /// The name the client logged in with, empty before the login says it.
    pub fn name(&self) -> String {
        self.text(host_call!(self.host, session_name(self.id)))
    }

    /// The address and port the client connects from.
    pub fn ip(&self) -> String {
        self.text(host_call!(self.host, session_ip(self.id)))
    }

    /// The transport of the connection, `nethernet`.
    pub fn transport(&self) -> String {
        self.text(host_call!(self.host, session_transport(self.id)))
    }

    /**
    Ends the session at once and tells the client `message`, at any step of its life.

    The server sends the message (`§` color codes work, at most 256 characters), closes the
    connection and goes no further with the login. Returns whether the order was given: `false`
    when the session is already gone or was told to end before.
    */
    pub fn disconnect(&self, message: &str) -> bool {
        host_call!(self.host, session_disconnect(self.id, FfiStr::new(message))).unwrap_or(false)
    }

    /// Ends the session at once without telling the client anything. Returns whether the order was given.
    pub fn close(&self) -> bool {
        host_call!(self.host, session_close(self.id)).unwrap_or(false)
    }

    fn text(&self, answer: Option<FfiStr>) -> String {
        answer.map(ffi_string).unwrap_or_default()
    }
}

impl std::fmt::Debug for Session {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Session")
            .field("id", &self.id)
            .finish()
    }
}
