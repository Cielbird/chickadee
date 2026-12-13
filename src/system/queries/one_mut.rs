use std::marker::PhantomData;

use crate::{
    component::{ComponentPool, DynComponentRef},
    CallContext, Component, QueriedMut, Query, QueryResponse, SystemFnType, SystemResult,
};

// component ref (mut, ref)
pub struct OneMut<C: Component>(PhantomData<C>);

impl<'a, C: Component> QueryResponse for QueriedMut<'a, C> {}

impl<C: Component> Query for OneMut<C> {
    type Response<'a> = QueriedMut<'a, C>;

    fn invoke_for_each(
        &self,
        components: &mut ComponentPool,
        mut ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult {
        let components = components
            .inner
            .iter_mut()
            .filter(|c| c.is::<C>())
            .collect::<Vec<&mut DynComponentRef>>();

        for next in components {
            let component: QueriedMut<C> = QueriedMut {
                component_id: next.id(),
                component: next.downcast_mut().unwrap(),
            };

            let resp = callback(component, &mut ctx);
            match resp {
                SystemResult::Ok => continue,
                SystemResult::Error => panic!("Error ! what to do..."),
            }
        }

        SystemResult::Ok
    }
}
