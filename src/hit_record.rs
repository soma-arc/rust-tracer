use crate::Ray;
use crate::Vec3;
use crate::material::Scatter;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct HitRecord {
    t: f64,
    p: Vec3,
    normal: Vec3,
    material: Arc<dyn Scatter>,
}

impl HitRecord {
    pub fn new(t: f64, p: Vec3, normal: Vec3, material: Arc<dyn Scatter>) -> HitRecord {
        HitRecord {
            t,
            p,
            normal,
            material,
        }
    }

    pub fn t(&self) -> f64 {
        self.t
    }

    pub fn p(&self) -> Vec3 {
        self.p
    }

    pub fn normal(&self) -> Vec3 {
        self.normal
    }

    pub fn material(&self) -> &Arc<dyn Scatter> {
        &self.material
    }
}

pub trait Hit {
    fn hit(&self, r: Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

pub struct HittableList {
    hittable_list: Vec<Box<dyn Hit>>,
}

impl Hit for HittableList {
    fn hit(&self, r: Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest = t_max;
        let mut rec = None;
        for obj in &self.hittable_list {
            if let Some(hit) = obj.hit(r, t_min, closest) {
                closest = hit.t();
                rec = Some(hit);
            }
        }
        return rec;
    }
}

impl HittableList {
    pub fn new(list: Vec<Box<dyn Hit>>) -> HittableList {
        HittableList {
            hittable_list: list,
        }
    }
}
