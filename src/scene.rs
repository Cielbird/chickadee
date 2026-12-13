use crate::component::{Component, ComponentId, ComponentPool};
use crate::entity::composition::CompositionTable;
use crate::entity::store::EntityStore;
use crate::entity::transform::TransformComponent;
use crate::entity::Entity;
use crate::event::OnEventContext;
use crate::system::SystemFnType;
use crate::{BoxedSystem, Collider, CollisionArena, Query, SystemTrigger};
use std::collections::VecDeque;
use std::time::Duration;

use super::entity::EntityId;

use super::error::*;

pub struct Scene {
    entities: EntityStore,
    components: ComponentPool,
    composition_table: CompositionTable,
    systems: Vec<BoxedSystem>,

    collision: CollisionArena,
}

impl Scene {
    pub fn new() -> Self {
        let entities = EntityStore::new();
        let composition_table = CompositionTable::new();
        let components = ComponentPool::new();
        let collision = CollisionArena::new();

        let systems = vec![];

        let mut scene = Self {
            entities,
            components,
            composition_table,
            systems,
            collision,
        };

        scene
            .add_component(scene.entities.root(), TransformComponent::new())
            .unwrap();

        scene
    }

    pub fn root(&self) -> EntityId {
        self.entities.root()
    }

    pub fn get_transform(&self, entity_id: &EntityId) -> ComponentId {
        self.get_first_component_id_from_entity::<TransformComponent>(entity_id)
            .expect("All entities must have transforms!") // TODO throw error
    }

    pub fn get_mut_transform(&mut self, entity_id: &EntityId) -> &mut TransformComponent {
        let id = &self.get_transform(entity_id);
        self.get_mut_component(id)
            .expect("All entities must have transforms!") // TODO throw error
    }

    // TODO put these in their own systems
    pub fn on_update(&mut self, _delta_time: Duration) {
        self.run_systems();

        // do collider logic
        self.collision.collider_pass(&mut self.components);

        // update transforms
        self.update_transforms();

        // clear transform dirty flags
        self.clear_dirty_transforms();
    }

    pub fn on_event(&mut self, event: &winit::event::WindowEvent) {
        for (component_id, entity_id) in self.composition_table.map.clone() {
            // swap component out
            let mut component = self
                .components
                .swap(&component_id, None)
                .expect("Component not found, scene corrupted!");

            // run update
            let _ = component.try_on_event(
                self,
                OnEventContext {
                    entity: entity_id,
                    component: component_id.clone(),
                    event: event.into(),
                },
            );

            // swap component back in
            if self
                .components
                .swap(&component_id, Some(component))
                .is_some()
            {
                panic!("Component duplicate found, scene corrupted!");
            }
        }
    }

    pub fn add_component<C: Component>(
        &mut self,
        entity: EntityId,
        component: C,
    ) -> Result<ComponentId> {
        if !self.entities.contains_entity(&entity) {
            return Err(Error::Other("Entity not found!".to_string()));
        }
        let id = self.components.insert(component).unwrap();

        self.composition_table.map.insert(id.clone(), entity);

        self.entities.add_component(entity, &id)?;

        Ok(id)
    }

    pub fn get_mut_component<C: Component>(&mut self, id: &ComponentId) -> Option<&mut C> {
        self.components.get_mut(id)
    }

    pub fn get_ref_component<C: Component>(&self, id: &ComponentId) -> Option<&C> {
        self.components.get_ref(id)
    }

    pub fn get_mut_first_component<C: Component>(&mut self) -> Option<&mut C> {
        self.components.get_mut_first()
    }

    pub fn get_ref_first_component<C: Component>(&self) -> Option<&C> {
        self.components.get_ref_first()
    }

    pub fn get_id_first_component<C: Component>(&self) -> Option<ComponentId> {
        self.components.get_id_first()
    }

    pub fn get_first_component_id_from_entity<C: Component>(
        &self,
        entity: &EntityId,
    ) -> Option<ComponentId> {
        let entity = self.entities.get(entity)?;
        for c in &entity.components {
            if let Some(_) = self.get_ref_component::<C>(&c) {
                return Some(c.clone());
            }
        }
        None
    }

    pub fn get_mut_disjoint_2<C1: Component, C2: Component>(
        &mut self,
        ids: [&ComponentId; 2],
    ) -> (Option<&mut C1>, Option<&mut C2>) {
        self.components.get_mut_disjoint_2(ids)
    }

    pub fn add_entity(&mut self, parent: EntityId, name: String) -> Result<EntityId> {
        let id = self.entities.add_entity(parent, name)?;

        let transform = TransformComponent::new();
        self.add_component(id, transform)?;

        Ok(id)
    }

    pub fn add_collider(&mut self, entity: EntityId, collider: Collider) {
        let transform = self.get_transform(&entity);
        self.collision.add_collider(entity, collider, transform)
    }

    pub fn get_component_entity(&self, comp_id: &ComponentId) -> Option<EntityId> {
        self.composition_table.get_entity(comp_id)
    }

    pub fn parent(&self, child_id: &EntityId) -> Option<EntityId> {
        self.entities.parent(child_id)
    }

    pub fn add_system<Q: Query>(&mut self, query: Q, func: SystemFnType<Q>, trig: SystemTrigger) {
        self.systems.push(BoxedSystem::new::<Q>(query, func, trig));
    }

    fn run_systems(&mut self) {
        // TODO systems need to be iterable
        for sys in &self.systems {
            sys.invoke(
                &mut self.components,
                &mut self.entities,
                &mut self.composition_table,
            );
        }
    }

    // TODO could be a system
    fn update_transforms(&mut self) {
        let mut frontier = VecDeque::new();
        frontier.push_front(self.root());
        // traverse transform tree from root
        loop {
            let next = frontier.pop_back();
            if next.is_none() {
                break;
            }
            let next = next.unwrap();
            let (children, new_global) = {
                let mut new_global = None;

                let current = self.get_mut_transform(&next);

                let dirty = current.is_dirty();
                if dirty {
                    new_global = Some(current.global());
                }

                let children = self.entities.children(&next).unwrap();
                (children.clone(), new_global)
            };
            for child in children {
                if let Some(new_global) = new_global {
                    let child = self.get_mut_transform(&child);
                    child.set_parent(new_global);
                }
                frontier.push_front(child);
            }
        }
    }

    /// Clear the dirty flags on each transform
    fn clear_dirty_transforms(&mut self) {
        let mut frontier = VecDeque::new();
        frontier.push_front(self.root());
        // traverse transform tree from root
        loop {
            let next = frontier.pop_back();
            if next.is_none() {
                break;
            }
            let next = next.unwrap();

            let current = self.get_mut_transform(&next);

            let dirty = current.is_dirty();
            // only if transform is dirty so are its children
            if dirty {
                current.clear_dirty();
                let children = self.entities.children(&next).unwrap();
                for child in children {
                    frontier.push_front(child.clone());
                }
            }
        }
    }

    pub(crate) fn entities(&self) -> Vec<EntityId> {
        self.entities.entities()
    }

    pub(crate) fn get_entity(&self, entity: &EntityId) -> Option<&Entity> {
        self.entities.get(entity)
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}
