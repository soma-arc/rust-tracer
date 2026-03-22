use crate::Vec3;
use crate::hit_record::Hit;
use crate::hit_record::HitRecord;
use crate::material::Lambertian;
use crate::material::Scatter;
use std::sync::Arc;

pub struct Sphere {
    center: Vec3,
    r: f64,
    material: Arc<dyn Scatter>,
}

impl Sphere {
    pub fn new(center: Vec3, r: f64, material: Arc<dyn Scatter>) -> Sphere {
        Sphere {
            center,
            r,
            material,
        }
    }

    pub fn center(&self) -> Vec3 {
        self.center
    }

    pub fn r(&self) -> f64 {
        self.r
    }
}

impl Hit for Sphere {
    fn hit(&self, r: crate::Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = r.origin() - self.center();
        let a = r.dir().dot(r.dir());
        let b = oc.dot(r.dir());
        let c = oc.dot(oc) - self.r * self.r;
        let discriminant = b * b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let tmp = (-b - discriminant.sqrt()) / a;
        if t_min < tmp && tmp < t_max {
            return Some(HitRecord::new(
                tmp,
                r.at(tmp),
                (r.at(tmp) - self.center) / self.r,
                self.material.clone(),
            ));
        }
        let other_t = (-b + discriminant.sqrt()) / a;
        if t_min < other_t && other_t < t_max {
            return Some(HitRecord::new(
                other_t,
                r.at(other_t),
                (r.at(other_t) - self.center) / self.r,
                self.material.clone(),
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ray::Ray;

    fn make_sphere() -> Sphere {
        Sphere::new(
            Vec3::new(0.0, 0.0, -1.0),
            0.5,
            Arc::new(Lambertian::new(Vec3::new(0, 0, 0))),
        )
    }

    #[test]
    fn test_hit() {
        // 球の中心に向かって撃つレイ → ヒットする
        let s = make_sphere();
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(r, 0.001, f64::MAX).is_some());
    }

    #[test]
    fn test_miss() {
        // 球の横を通るレイ → ヒットしない
        let s = make_sphere();
        let r = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(r, 0.001, f64::MAX).is_none());
    }

    #[test]
    fn test_hit_t_range() {
        // t_max より遠い交点はヒットしない
        let s = make_sphere();
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        assert!(s.hit(r, 0.001, 0.1).is_none());
    }

    #[test]
    fn test_hit_normal() {
        // 球の正面から当たったとき法線は手前を向く
        let s = make_sphere();
        let r = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
        let rec = s.hit(r, 0.001, f64::MAX).unwrap();
        // 法線のz成分は正（カメラ方向）
        assert!(rec.normal().dot(Vec3::new(0.0, 0.0, 1.0)) > 0.0);
    }
}
