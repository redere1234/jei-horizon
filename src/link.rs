//! 0.5.5: which half of this mod is on the other end of the connection, with no game calls.
//!
//! The mod is `side = "both_optional"`: a client joins any server, with or without this mod,
//! and neither half is compared at join. Whether the server half is there is read from the
//! connection itself, once it has been negotiated:
//!
//! - Horizon negotiates every optional payload channel during the configuration phase (its
//!   `horizon:payloads` exchange). `has_channel("jei_horizon:cheat")` is true only when the
//!   server declared the same channel, so the server runs this mod's server half: cheat mode
//!   gives through it (permission checked by the server), drops into slots, and `/jei …`.
//! - A server that did not negotiate Horizon's payloads (vanilla, Paper…) or a Horizon server
//!   without this mod answers false: the client works alone (list, search, recipes, uses,
//!   bookmarks, transfer with vanilla's packets), and cheat mode falls back to `/give`.
//! - Single player and a LAN host run the server half in the integrated server: full.
//!
//! On top of that, the first cheat-mode query is a round trip: if the server half does not
//! answer within [`REPLY_TIMEOUT_MS`] (an old or broken server half, a lost packet), the
//! client stops waiting and uses `/give`, so the button never stays on "asking" forever.

/// What the client knows about the server half.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Not connected, or the connection's channels are not negotiated yet.
    Unknown,
    /// The server runs this mod's server half.
    Full,
    /// No server half: client-only features, cheat mode through `/give`.
    ClientOnly,
}

/// How long a cheat-mode query waits for the server half's answer.
pub const REPLY_TIMEOUT_MS: u64 = 5_000;

/// The link from what the connection says. `negotiated` is false while disconnected or
/// before the configuration phase froze the peer's channels (nothing can be told yet).
pub fn classify(negotiated: bool, has_cheat_channel: bool) -> Link {
    match (negotiated, has_cheat_channel) {
        (false, _) => Link::Unknown,
        (true, true) => Link::Full,
        (true, false) => Link::ClientOnly,
    }
}

/// Whether a query sent at `sent_ms` has waited too long by `now_ms`. A clock that went
/// backwards (a new world's clock) counts as expired rather than waiting for ever.
pub fn expired(sent_ms: u64, now_ms: u64) -> bool {
    now_ms < sent_ms || now_ms - sent_ms >= REPLY_TIMEOUT_MS
}

/// The tooltip line's translation key for a link (the config button shows it).
pub fn status_key(link: Link) -> Option<&'static str> {
    match link {
        Link::Unknown => None,
        Link::Full => Some("jei_horizon.server.full"),
        Link::ClientOnly => Some("jei_horizon.server.client_only"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_known_before_negotiation() {
        assert_eq!(classify(false, false), Link::Unknown);
        // A stale answer from a closed connection is not trusted either.
        assert_eq!(classify(false, true), Link::Unknown);
    }

    #[test]
    fn the_cheat_channel_tells_the_server_half() {
        assert_eq!(classify(true, true), Link::Full);
        assert_eq!(classify(true, false), Link::ClientOnly);
    }

    #[test]
    fn a_query_times_out() {
        assert!(!expired(1_000, 1_000));
        assert!(!expired(1_000, 1_000 + REPLY_TIMEOUT_MS - 1));
        assert!(expired(1_000, 1_000 + REPLY_TIMEOUT_MS));
        assert!(expired(1_000, 10));
    }

    #[test]
    fn status_lines() {
        assert_eq!(status_key(Link::Unknown), None);
        assert_eq!(status_key(Link::Full), Some("jei_horizon.server.full"));
        assert_eq!(status_key(Link::ClientOnly), Some("jei_horizon.server.client_only"));
    }
}
