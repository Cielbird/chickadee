use std::marker::PhantomData;

use crate::{Component, component::ComponentPool};

pub trait SystemArgs: Sized + 'static {
    type Item<'a>;
    fn query<'a>(pool: &'a mut ComponentPool) -> Option<Self::Item<'a>>;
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

