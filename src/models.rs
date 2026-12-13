//! Metre-scale models with a common local origin at ground level.
//! Keep placement randomness separate from age so a plant retains its identity.
mod bench;
mod ground;
mod shapes;
mod trees;

use crate::catalog::{Form, Species};
use crate::mesh::Mesh;
pub use bench::bench;
use shapes::Random;

pub fn plant(m: &mut Mesh, species: &Species, year: f32, seed: u32) {
    let (h, diameter) = species.size(year);
    let r = diameter * 0.5;
    let mut random = Random::new(seed);
    let age = (year * 0.1).clamp(0., 1.);
    match species.form {
        Form::Round | Form::Spreading | Form::Column | Form::Conifer | Form::Weeping =>
            trees::broadleaf(m, species, h, r, age, &mut random),
        Form::Whorled => trees::whorled(m, species, h, r, &mut random),
        Form::Palm => trees::palm(m, species, h, r, age, &mut random),
        Form::Shrub => ground::shrub(m, species, h, r, &mut random),
        Form::Flower => ground::flower(m, species, h, r, &mut random),
        Form::Grass => ground::grass(m, species, h, r, &mut random),
    }
}
