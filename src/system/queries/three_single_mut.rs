use std::marker::PhantomData;

use crate::{
    component::{ComponentId, ComponentPool},
    CallContext, Component, QueriedMut, Query, QueryResponse, SystemFnType, SystemResult,
};

// component ref (mut, ref)
pub struct ThreeSingleMut<C1: Component, C2: Component, C3: Component> {
    first: ComponentId,
    second: ComponentId,
    third: ComponentId,
    _p: PhantomData<(C1, C2, C3)>,
}

pub fn three_single<C1: Component, C2: Component, C3: Component>(
    first: ComponentId,
    second: ComponentId,
    third: ComponentId,
) -> ThreeSingleMut<C1, C2, C3> {
    ThreeSingleMut::<C1, C2, C3> {
        first,
        second,
        third,
        _p: PhantomData,
    }
}

impl<'a, C1: Component, C2: Component, C3: Component> QueryResponse
    for (QueriedMut<'a, C1>, QueriedMut<'a, C2>, QueriedMut<'a, C3>)
{
}

impl<C1: Component, C2: Component, C3: Component> Query for ThreeSingleMut<C1, C2, C3> {
    type Response<'a> = (QueriedMut<'a, C1>, QueriedMut<'a, C2>, QueriedMut<'a, C3>);

    fn invoke_for_each(
        &self,
        components: &mut ComponentPool,
        mut ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult {
        let (c1, c2, c3) =
            components.get_mut_disjoint_3::<C1, C2, C3>([&self.first, &self.second, &self.third]);

        callback(
            (
                QueriedMut {
                    component_id: self.first.clone(),
                    component: c1.unwrap(),
                },
                QueriedMut {
                    component_id: self.second.clone(),
                    component: c2.unwrap(),
                },
                QueriedMut {
                    component_id: self.third.clone(),
                    component: c3.unwrap(),
                },
            ),
            &mut ctx,
        )
    }
}
