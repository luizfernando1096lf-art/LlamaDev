use llamadev_common::traits::{Message, MessageRole};

pub struct SessionManager {
    messages: Vec<Message>,
    max_messages: usize,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            messages: Vec::new(),
            max_messages: 100,
        }
    }

    pub fn with_max_messages(mut self, max: usize) -> Self {
        self.max_messages = max;
        self
    }

    pub fn create_session(&mut self) {
        self.messages.clear();
    }

    pub fn add_message(&mut self, role: MessageRole, content: impl Into<String>) {
        let mut c = content.into();
        // Truncate single message to 50k chars to avoid OOM
        if c.len() > 50_000 {
            c.truncate(50_000);
        }
        self.messages.push(Message { role, content: c });
        // Enforce cap: keep most recent max_messages
        if self.messages.len() > self.max_messages {
            let drain = self.messages.len() - self.max_messages;
            self.messages.drain(0..drain);
        }
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    pub fn history(&self) -> &[Message] {
        &self.messages
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn message_count(&self) -> usize {
        self.messages.len()
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_session_is_empty() {
        let session = SessionManager::new();
        assert!(session.is_empty());
        assert_eq!(session.message_count(), 0);
    }

    #[test]
    fn test_add_message() {
        let mut session = SessionManager::new();
        session.add_message(MessageRole::User, "Hello");
        assert_eq!(session.message_count(), 1);
        assert!(!session.is_empty());
    }

    #[test]
    fn test_add_multiple_messages() {
        let mut session = SessionManager::new();
        session.add_message(MessageRole::User, "Hello");
        session.add_message(MessageRole::Assistant, "Hi there");
        session.add_message(MessageRole::User, "How are you?");
        assert_eq!(session.message_count(), 3);
    }

    #[test]
    fn test_history_returns_messages() {
        let mut session = SessionManager::new();
        session.add_message(MessageRole::User, "msg1");
        session.add_message(MessageRole::Assistant, "msg2");

        let history = session.history();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].role, MessageRole::User);
        assert_eq!(history[0].content, "msg1");
        assert_eq!(history[1].role, MessageRole::Assistant);
        assert_eq!(history[1].content, "msg2");
    }

    #[test]
    fn test_clear_session() {
        let mut session = SessionManager::new();
        session.add_message(MessageRole::User, "Hello");
        session.add_message(MessageRole::Assistant, "Hi");

        session.clear();
        assert!(session.is_empty());
        assert_eq!(session.message_count(), 0);
    }

    #[test]
    fn test_create_session() {
        let mut session = SessionManager::new();
        session.add_message(MessageRole::User, "old message");

        session.create_session();
        assert!(session.is_empty());
    }

    #[test]
    fn test_default_is_empty() {
        let session = SessionManager::default();
        assert!(session.is_empty());
    }

    #[test]
    fn test_add_message_with_string() {
        let mut session = SessionManager::new();
        let msg = "owned string".to_string();
        session.add_message(MessageRole::User, msg);
        assert_eq!(session.message_count(), 1);
        assert_eq!(session.history()[0].content, "owned string");
    }
}
