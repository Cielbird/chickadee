use std::{any::TypeId, marker::PhantomData};

use crate::{
    component::{ComponentPool, DynComponentRef},
    CallContext, Component, QueriedMut, Query, QueryResponse, SystemFnType, SystemResult,
};

// component ref (mut, ref)
pub struct TwoMut<C1: Component, C2: Component>(PhantomData<(C1, C2)>);

pub fn two_mut<C1: Component, C2: Component>() -> TwoMut<C1, C2>{
    TwoMut(PhantomData)
}

impl<C1: Component, C2: Component> QueryResponse for (QueriedMut<'_, C1>, QueriedMut<'_, C2>) {}

impl<C1: Component, C2: Component> Query for TwoMut<C1, C2> {
    type Response<'a> = (QueriedMut<'a, C1>, QueriedMut<'a, C2>);

    fn invoke_for_each(
        &self,
        components: &mut ComponentPool,
        ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult {
        if TypeId::of::<C1>() != TypeId::of::<C2>() {
            Self::invoke_different_types(components, ctx, callback)
        } else {
            Self::invoke_same_types(components, ctx, callback)
        }
    }
}

impl<C1: Component, C2: Component> TwoMut<C1, C2> {
    fn invoke_different_types(
        components: &mut ComponentPool,
        mut ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult {
        debug_assert!(TypeId::of::<C1>() != TypeId::of::<C2>());

        let c1_positions = components
            .inner
            .iter()
            .enumerate()
            .filter(|(_idx, c)| c.is::<C1>())
            .map(|(idx, _)| idx)
            .collect::<Vec<usize>>();
        let c2_positions = components
            .inner
            .iter()
            .enumerate()
            .filter(|(_idx, c)| c.is::<C2>())
            .map(|(idx, _)| idx)
            .collect::<Vec<usize>>();

        for c1_idx in 0..c1_positions.len() {
            for c2_idx in 0..c2_positions.len() {
                let c1_pos = c1_positions[c1_idx];
                let c2_pos = c2_positions[c2_idx];
                let [c1, c2]: [&mut DynComponentRef; 2] =
                    components.inner.get_disjoint_mut([c1_pos, c2_pos]).unwrap();

                let resp = callback(
                    (
                        QueriedMut {
                            component_id: c1.id(),
                            component: c1.downcast_mut().unwrap(),
                        },
                        QueriedMut {
                            component_id: c2.id(),
                            component: c2.downcast_mut().unwrap(),
                        },
                    ),
                    &mut ctx,
                );

                match resp {
                    SystemResult::Ok => continue,
                    SystemResult::Error => panic!("Error ! what to do..."),
                }
            }
        }

        SystemResult::Ok
    }

    fn invoke_same_types(
        components: &mut ComponentPool,
        mut ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult {
        debug_assert!(TypeId::of::<C1>() == TypeId::of::<C2>());

        let positions = components
            .inner
            .iter()
            .enumerate()
            .filter(|(_idx, c)| c.is::<C1>())
            .map(|(idx, _)| idx)
            .collect::<Vec<usize>>();

        for c1_idx in 0..positions.len() {
            for c2_idx in (c1_idx+1)..positions.len() {
                let c1_pos = positions[c1_idx];
                let c2_pos = positions[c2_idx];
                let [c1, c2]: [&mut DynComponentRef; 2] =
                    components.inner.get_disjoint_mut([c1_pos, c2_pos]).unwrap();

                let resp = callback(
                    (
                        QueriedMut {
                            component_id: c1.id(),
                            component: c1.downcast_mut().unwrap(),
                        },
                        QueriedMut {
                            component_id: c2.id(),
                            component: c2.downcast_mut().unwrap(),
                        },
                    ),
                    &mut ctx,
                );

                match resp {
                    SystemResult::Ok => continue,
                    SystemResult::Error => panic!("Error ! what to do..."),
                }
            }
        }

        SystemResult::Ok
    }
}
