use llamadev_common::events::{Event, EventHandler, EventType};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Default)]
pub struct EventBus {
    handlers: RwLock<HashMap<EventType, Vec<Arc<dyn EventHandler>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, event_type: EventType, handler: Arc<dyn EventHandler>) {
        let mut handlers = self.handlers.write().unwrap_or_else(|e| e.into_inner());
        handlers.entry(event_type).or_default().push(handler);
    }

    pub fn publish(&self, event: &Event) -> anyhow::Result<()> {
        let handlers = self.handlers.read().unwrap_or_else(|e| e.into_inner());
        if let Some(event_handlers) = handlers.get(&event.event_type) {
            let mut first_err: Option<anyhow::Error> = None;
            for handler in event_handlers {
                if let Err(e) = handler.handle(event)
                    && first_err.is_none()
                {
                    first_err = Some(e);
                }
            }
            if let Some(e) = first_err {
                return Err(e);
            }
        }
        Ok(())
    }
}
