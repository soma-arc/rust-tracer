use crate::Vec3;
use rand::RngExt;

pub fn random_in_unit_sphere() -> Vec3 {
    let mut rng = rand::rng();
    loop {
        let p = Vec3::new(
            rng.random::<f64>(),
            rng.random::<f64>(),
            rng.random::<f64>(),
        );
        if p.length_squared() < 1.0 {
            break p;
        }
    }
}

pub fn random_in_unit_disk() -> Vec3 {
    let mut rng = rand::rng();
    loop {
        let p = Vec3::new(rng.random::<f64>(), rng.random::<f64>(), 0.0) * 2.0 - Vec3::new(1, 1, 0);
        if p.length_squared() < 1.0 {
            break p;
        }
    }
}
