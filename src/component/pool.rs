use std::marker::PhantomData;

use crate::component::ComponentId;
use crate::error::*;
use crate::system::SystemArgs;

use crate::{component::DynComponentRef, Component};

pub struct ComponentPool {
    inner: Vec<DynComponentRef>,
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

pub struct Mut<C>(PhantomData<C>);

impl<C: Component> SystemArgs for Mut<C> {
    type Item<'a> = &'a mut C;

    fn query<'a>(pool: &'a mut ComponentPool) -> Option<&'a mut C> {
        for comp in &mut pool.inner {
            if let Ok(comp) = comp.downcast_mut::<C>() {
                return Some(comp);
            }
        }
        None
    }
}

impl<C1: Component, C2: Component> SystemArgs for (Mut<C1>, Mut<C2>) {
    type Item<'a> = (&'a mut C1, &'a mut C2);

    fn query<'a>(pool: &'a mut ComponentPool) -> Option<(&'a mut C1, &'a mut C2)> {
        // needs disjoint access into `inner` by TypeId — your
        // get_mut_disjoint_2 stub is the right shape for this
        todo!()
    }
}
