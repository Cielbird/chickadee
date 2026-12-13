use crate::{
    component::Component,
    model::{Material, Mesh},
};

use super::super::{event::OnEventContext, scene::Scene};

pub struct Model {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
}

impl Component for Model {
    fn on_event(&mut self, _scene: &mut Scene, _context: OnEventContext) {}
}
