use std::collections::HashMap;

use crate::{component::ComponentId, EntityId};

// Associates entities with the components that are compose them
#[derive(Debug, Clone)]
pub struct CompositionTable {
    pub map: HashMap<ComponentId, EntityId>,
}

impl CompositionTable {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn get_entity(&self, component: &ComponentId) -> Option<EntityId> {
        self.map.get(component).copied()
    }
}
