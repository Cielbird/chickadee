use core::panic;
use std::mem;

use crate::component::ComponentId;

use crate::{component::DynComponentRef, Component};

pub struct ComponentPool {
    pub inner: Vec<DynComponentRef>,
}

impl ComponentPool {
    pub(crate) fn new() -> Self {
        Self { inner: vec![] }
    }

    pub(crate) fn swap(
        &mut self,
        id: &super::ComponentId,
        replace_with: Option<DynComponentRef>,
    ) -> Option<DynComponentRef> {
        if let Some(idx) = self.index_of(id) {
            let mut old = replace_with;
            if let Some(old) = &mut old {
                mem::swap(&mut self.inner[idx], old);
            } else {
                old = Some(self.inner.remove(idx));
            }

            old
        } else {
            self.inner.push(replace_with.unwrap());

            None
        }
    }

    pub(crate) fn get_mut<C: Component>(&mut self, id: &super::ComponentId) -> Option<&mut C> {
        let idx = self.index_of(id)?;
        let comp = &mut self.inner[idx];

        Some(comp.downcast_mut().ok()?)
    }

    pub(crate) fn get_ref<C: Component>(&self, id: &super::ComponentId) -> Option<&C> {
        let comp = &self.inner[self.index_of(id)?];

        Some(comp.downcast_ref().ok()?)
    }

    pub(crate) fn get_mut_first<C: Component>(&mut self) -> Option<&mut C> {
        let idx = self.inner.iter().position(|c| c.is::<C>())?;
        let comp = &mut self.inner[idx];

        Some(comp.downcast_mut().ok()?)
    }

    pub(crate) fn get_ref_first<C: Component>(&self) -> Option<&C> {
        let idx = self.inner.iter().position(|c| c.is::<C>())?;
        let comp = &self.inner[idx];

        Some(comp.downcast_ref().ok()?)
    }

    pub(crate) fn get_id_first(&self) -> Option<super::ComponentId> {
        todo!()
    }

    pub(crate) fn insert<C: Component>(&mut self, component: C) -> Option<ComponentId> {
        let c = DynComponentRef::new(component);
        let id = c.id();
        self.inner.push(c);

        Some(id)
    }

    pub(crate) fn get_mut_disjoint_2<C1: Component, C2: Component>(
        &mut self,
        [id1, id2]: [&ComponentId; 2],
    ) -> (Option<&mut C1>, Option<&mut C2>) {
        let i = self.index_of(id1);
        let j = self.index_of(id2);

        match (i, j) {
            (Some(i), Some(j)) if i != j => match self.inner.get_disjoint_mut([i, j]) {
                Ok([a, b]) => (a.downcast_mut::<C1>().ok(), b.downcast_mut::<C2>().ok()),
                Err(_) => (None, None), // index out of bounds
            },
            // Same id twice, or only the first was found
            (Some(i), _) => (
                self.inner
                    .get_mut(i)
                    .and_then(|c| c.downcast_mut::<C1>().ok()),
                None,
            ),
            (None, Some(j)) => (
                None,
                self.inner
                    .get_mut(j)
                    .and_then(|c| c.downcast_mut::<C2>().ok()),
            ),
            (None, None) => (None, None), // TODO if one isn't found, should just return a err. See disjpint3 for other todo
        }
    }
    pub(crate) fn get_mut_disjoint_3<C1: Component, C2: Component, C3: Component>(
        &mut self,
        [id1, id2, id3]: [&ComponentId; 3],
    ) -> (Option<&mut C1>, Option<&mut C2>, Option<&mut C3>) {
        let i = self.index_of(id1);
        let j = self.index_of(id2);
        let k = self.index_of(id3);

        match (i, j, k) {
            (Some(i), Some(j), Some(k)) if (i != j && i != k && j != k) => {
                match self.inner.get_disjoint_mut([i, j, k]) {
                    Ok([a, b, c]) => (
                        a.downcast_mut::<C1>().ok(),
                        b.downcast_mut::<C2>().ok(),
                        c.downcast_mut::<C3>().ok(),
                    ),
                    Err(_) => (None, None, None), // index out of bounds
                }
            }
            _ => panic!("Error getting disjoint !") // TODO should return a result
        }
    }

    fn index_of(&self, id: &ComponentId) -> Option<usize> {
        self.inner.iter().position(|c| c.id() == *id)
    }
}
