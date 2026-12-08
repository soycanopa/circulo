//! Whether the window can still reach the daemon.
//!
//! The daemon is a child of the app; when it stops, the reader thread closes
//! the message channel. The window keeps what it already drew, but it must stop
//! pretending a prompt went anywhere. This type is the single switch behind
//! that rule, and it carries the reason the banner shows.

/// Live until the channel closes; then read-only, with the reason kept.
#[derive(Default)]
pub struct Connection {
    lost: Option<String>,
}

impl Connection {
    /// Whether requests may still be sent. False once the channel closed.
    pub fn is_live(&self) -> bool {
        self.lost.is_none()
    }

    /// Marks the connection lost. The first reason wins: anything later is a
    /// consequence of it and would only churn the banner.
    pub fn lose(&mut self, reason: impl Into<String>) {
        if self.lost.is_none() {
            self.lost = Some(reason.into());
        }
    }

    /// The reason to show, when there is one.
    pub fn reason(&self) -> Option<&str> {
        self.lost.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::Connection;

    #[test]
    fn a_new_connection_is_live() {
        let connection = Connection::default();
        assert!(connection.is_live());
        assert_eq!(connection.reason(), None);
    }

    #[test]
    fn losing_it_makes_requests_refuse() {
        let mut connection = Connection::default();
        connection.lose("the daemon stopped");
        assert!(!connection.is_live());
        assert_eq!(connection.reason(), Some("the daemon stopped"));
    }

    #[test]
    fn the_first_reason_wins() {
        let mut connection = Connection::default();
        connection.lose("first");
        connection.lose("second");
        assert_eq!(connection.reason(), Some("first"));
    }
}
