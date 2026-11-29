use std::collections::BTreeSet;
use std::fmt;

use parking_lot::Mutex;

/// The names met so far, each kept once for as long as the plugin runs: a server has few worlds.
static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// The name of a world, in a value small enough to be copied with a [`Location`](crate::types::Location).
///
/// ```
/// use bss_api::prelude::*;
///
/// let spot = Location::new(0.5, 64.0, 0.5).in_world("lobby");
/// assert_eq!(spot.world, "lobby");
/// assert!(Location::new(0.5, 64.0, 0.5).world.is_unspecified());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WorldName(&'static str);

impl WorldName {
    /// No world in particular: wherever a call takes such a place, the one at hand is meant.
    pub const UNSPECIFIED: Self = Self("");

    /// The world named `name`; [`UNSPECIFIED`](Self::UNSPECIFIED) when empty.
    pub fn new(name: &str) -> Self {
        if name.is_empty() {
            return Self::UNSPECIFIED;
        }
        let mut names = NAMES.lock();
        if let Some(&kept) = names.get(name) {
            return Self(kept);
        }
        let kept: &'static str = Box::leak(Box::from(name));
        names.insert(kept);
        Self(kept)
    }

    /// The name, empty when no world is specified.
    pub fn as_str(self) -> &'static str {
        self.0
    }

    /// Whether no world is specified.
    pub fn is_unspecified(self) -> bool {
        self.0.is_empty()
    }
}

impl From<&str> for WorldName {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl PartialEq<str> for WorldName {
    fn eq(&self, name: &str) -> bool {
        self.0 == name
    }
}

impl PartialEq<&str> for WorldName {
    fn eq(&self, name: &&str) -> bool {
        self.0 == *name
    }
}

impl fmt::Display for WorldName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
