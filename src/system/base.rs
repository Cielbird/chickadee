use std::{marker::PhantomData, time::Duration};

use crate::{
    component::ComponentPool,
    entity::{composition::CompositionTable, store::EntityStore},
    Query,
};


pub enum SystemResult {
    Ok,
    Error,
}

pub enum SystemTrigger {
    Update, // 60Hz scheduling
    Event,  // released on new window event
}

pub struct BoxedSystem {
    inner: Box<dyn SystemTrait>,
    trigger: SystemTrigger,
}
impl BoxedSystem {
    pub fn new<Q>(query: Q, func: SystemFnType<Q>, trig: SystemTrigger) -> Self
    where
        Q: Query,
    {
        Self {
            inner: Box::new(System::new(query, func)),
            trigger: trig,
        }
    }

    pub fn invoke(
        &self,
        components: &mut ComponentPool,
        entities: &mut EntityStore,
        composition: &mut CompositionTable,
    ) -> SystemResult {
        self.inner.invoke(components, entities, composition)
    }
}

pub struct System<Q: Query> {
    query: Q,
    func: SystemFnType<Q>,
}

pub trait SystemTrait: Send + Sync {
    fn invoke(
        &self,
        components: &mut ComponentPool,
        entities: &mut EntityStore,
        composition: &mut CompositionTable,
    ) -> SystemResult;
}
impl<Q: Query> SystemTrait for System<Q> {
    fn invoke(
        &self,
        components: &mut ComponentPool,
        entities: &mut EntityStore,
        composition: &mut CompositionTable,
    ) -> SystemResult {
        self.invoke(components, entities, composition)
    }
}

impl<Q: Query> System<Q> {
    pub(crate) fn invoke(
        &self,
        components: &mut ComponentPool,
        entities: &mut EntityStore,
        compositions: &mut CompositionTable,
    ) -> SystemResult {
        let ctx = CallContext {
            entities,
            compositions,
            period: Duration::from_secs_f64(1.0 / 110.0),
        };
        // call func on each reponse of the query :
        self.query.invoke_for_each(components, ctx, self.func)
    }

    pub(crate) fn new(query: Q, func: SystemFnType<Q>) -> Self {
        Self {
            query,
            func,
        }
    }
}

pub struct CallContext<'a> {
    pub entities: &'a mut EntityStore,
    pub compositions: &'a mut CompositionTable,
    pub period: Duration,
}

pub type SystemFnType<Q: Query> = fn(Q::Response<'_>, &mut CallContext) -> SystemResult;
