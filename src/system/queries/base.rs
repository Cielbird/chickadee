use crate::{
    CallContext, Component, SystemFnType, SystemResult, component::{ComponentId, ComponentPool},
};

pub trait SystemArgs: Sized + 'static {}

// Represents a query from the component base. 0 size struct that uses the type system.
pub trait Query: Send + Sync + 'static {
    type Response<'a>: QueryResponse;
    fn invoke_for_each(
        &self,
        components: &mut ComponentPool,
        ctx: CallContext,
        callback: SystemFnType<Self>,
    ) -> SystemResult;
}

pub trait QueryResponse {}

pub struct QueriedMut<'a, C: Component> {
    pub component_id: ComponentId,
    pub component: &'a mut C,
}
