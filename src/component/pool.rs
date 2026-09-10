use std::marker::PhantomData;

use crate::component::ComponentId;
use crate::error::*;
use crate::system::SystemArgs;

use crate::{component::DynComponentRef, Component};

pub struct ComponentPool {
    pub inner: Vec<DynComponentRef>,
}

impl ComponentPool {
    pub fn query_components<'a, A: SystemArgs>(&'a mut self) -> Option<A::Item<'a>> {
        A::query(self)
    }

    pub(crate) fn new() -> Self {
        Self { inner: vec![] }
    }

    pub(crate) fn swap(
        &self,
        component_id: &super::ComponentId,
        replace_with: Option<DynComponentRef>,
    ) -> Option<DynComponentRef> {
        todo!()
    }
    
    pub(crate) fn get_mut<C: Component>(&self, id: &super::ComponentId) -> Option<&mut C> {
        todo!()
    }
    
    pub(crate) fn get_ref<C: Component>(&self, id: &super::ComponentId) -> Option<&C> {
        todo!()
    }
    
    pub(crate) fn get_mut_first<C: Component>(&self) -> Option<&mut C> {
        todo!()
    }
    
    pub(crate) fn get_ref_first<C: Component>(&self) -> Option<&C> {
        todo!()
    }
    
    pub(crate) fn get_id_first(&self) -> Option<super::ComponentId> {
        todo!()
    }
    
    pub(crate) fn insert<C: Component>(&self, component: C) -> Option<ComponentId> {
        todo!()
    }
    
    pub(crate) fn get_mut_disjoint_2<C1: Component, C2: Component>(&self, ids: [&ComponentId; 2]) -> (Option<&mut C1>, Option<&mut C2>) {
        todo!()
    }
}
