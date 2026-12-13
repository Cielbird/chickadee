use std::collections::HashMap;

use crate::{
    component::ComponentId,
    entity::{composition::CompositionTable, Entity},
    EntityId,
};

use crate::error::*;

pub(crate) struct Node {
    parent: Option<EntityId>,
    children: Vec<EntityId>,
    pub entity: Entity,
}

pub struct EntityStore {
    /// Graph of entities
    nodes: HashMap<EntityId, Node>,
    root: EntityId,
}

impl EntityStore {
    pub fn new() -> Self {
        let root = EntityId::new();
        let mut nodes = HashMap::new();
        nodes.insert(
            root,
            Node {
                parent: None,
                children: vec![],
                entity: Entity::new("root".to_string()),
            },
        );

        Self { nodes, root }
    }

    pub fn add_entity(&mut self, parent: EntityId, name: String) -> Result<EntityId> {
        let id = EntityId::new();
        let new_node = Node {
            parent: Some(parent),
            children: vec![],
            entity: Entity::new(name),
        };

        if let Some(parent_node) = self.nodes.get_mut(&parent) {
            parent_node.children.push(id);
        }

        self.nodes.insert(id, new_node);

        Ok(id)
    }

    pub fn add_component(&mut self, entity: EntityId, component: &ComponentId) -> Result<()> {
        if !self.contains_entity(&entity) {
            return Err(Error::Other("Entity not found!".to_string()));
        }

        let entity_node = self.nodes.get_mut(&entity).unwrap();
        entity_node.entity.components.push(component.clone());

        Ok(())
    }

    pub fn contains_entity(&self, id: &EntityId) -> bool {
        self.nodes.contains_key(id)
    }

    pub fn root(&self) -> EntityId {
        self.root
    }

    pub fn get(&self, entity: &EntityId) -> Option<&Entity> {
        Some(&self.nodes.get(entity)?.entity)
    }

    pub fn parent(&self, child_id: &EntityId) -> Option<EntityId> {
        self.nodes.get(child_id)?.parent
    }

    pub fn children(&self, parent: &EntityId) -> Option<&Vec<EntityId>> {
        Some(&self.nodes.get(parent)?.children)
    }

    pub fn entities(&self) -> Vec<EntityId> {
        self.nodes.keys().cloned().collect::<Vec<_>>()
    }
}
