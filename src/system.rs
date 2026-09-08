use std::any::{Any, TypeId};

use crate::Component;

pub struct System {
    query: QueryDesc,
    func: *const (),
}

pub enum SystemResult {
    Ok,
    Error,
}

type SystemFn<A> = fn(A) -> SystemResult;

impl System {
    pub fn new<A: SystemArgs>(func: SystemFn<A>) -> Self {
        let query = A::query_desc();
        let func = func as *const ();
        Self { query, func }
    }

    pub fn call<A: SystemArgs>(&self, args: A) -> Result<SystemResult, ()> {
        // SAFETY : We assume anything implementing SystemArgs' query_desc will return a unique
        //  description. If it is non-unique, there is a safety risk.
        //  The SystemArgs -> QueryDesc relation needs to be one-to-one
        if A::query_desc() == self.query {
            unsafe {
                return Ok(self.call_unsafe(args));
            }
        }
        Err(())
    }

    unsafe fn call_unsafe<A: SystemArgs>(&self, args: A) -> SystemResult {
        let func = std::mem::transmute::<*const (), SystemFn<A>>(self.func);
        func(args)
    }
}

trait SystemArgs: Sized {
    // must be a one-to-one function. If any two argument types share a query desc, there is a
    // safety risk. See System::call
    fn query_desc() -> QueryDesc;
}

impl<C: Component> SystemArgs for (&mut C, &mut C) {
    fn query_desc() -> QueryDesc {
        let id = TypeId::of::<C>();
        QueryDesc {
            inputs: vec![CompPatQuery::Pair(ComponentQuery::Mut(id))],
        }
    }
}

#[derive(Debug, PartialEq)]
struct QueryDesc {
    inputs: Vec<CompPatQuery>,
}

// Component pattern query : A way of searching for a set of components
#[derive(Debug, PartialEq)]
enum CompPatQuery {
    Single(ComponentQuery),
    Pair(ComponentQuery),
    With(ComponentQuery, TypeId),
}

#[derive(Debug, PartialEq)]
enum ComponentQuery {
    Ref(TypeId),
    Mut(TypeId),
}

#[test]
fn test() {
    use crate::Collider;
    use cgmath::vec3;

    fn update(args: (&mut Collider, &mut Collider)) -> SystemResult {
        SystemResult::Ok
    }

    let sys = System::new(update);

    let mut a = Collider::new_aabb(vec3(0.0, 0.0, 0.0), vec3(1.0, 1.0, 1.0), true);
    let mut b = Collider::new_aabb(vec3(1.0, 1.0, 0.0), vec3(1.0, 1.0, 1.0), true);

    let _ = sys.call((&mut a, &mut b)).unwrap();
}
