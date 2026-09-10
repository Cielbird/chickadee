use crate::component::ComponentPool;

pub enum SystemResult {
    Ok,
    Error,
}

pub struct System {
    inner: Box<dyn SystemFn>,
}

impl System {
    pub(crate) fn call(&self, components: &mut ComponentPool) -> SystemResult {
        self.inner.call(components)
    }

    pub(crate) fn new<A>(f: SystemFnType<A>) -> Self
    where
        A: SystemArgs,
    {
        let f = SystemFnWrapper { inner: f };
        Self { inner: Box::new(f) }
    }
}

trait SystemFn: Sync + Send + 'static {
    fn call(&self, components: &mut ComponentPool) -> SystemResult;
}

impl<A: SystemArgs> SystemFn for SystemFnWrapper<A> {
    fn call(&self, components: &mut ComponentPool) -> SystemResult {
        match A::query(components) {
            Some(args) => (self.inner)(args),
            None => SystemResult::Error,
        }
    }
}

// for implementing SystemFn trait
struct SystemFnWrapper<A: SystemArgs> {
    inner: SystemFnType<A>
}

pub type SystemFnType<A> = for<'a> fn(<A as SystemArgs>::Item<'a>) -> SystemResult;

pub trait SystemArgs: Sized + 'static {
    type Item<'a>;
    fn query<'a>(pool: &'a mut ComponentPool) -> Option<Self::Item<'a>>;
}
