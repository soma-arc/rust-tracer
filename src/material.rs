use crate::Ray;
use crate::Vec3;
use crate::hit_record::HitRecord;
use crate::random;
use rand::RngExt;

pub trait Scatter: std::fmt::Debug {
    fn scatter(&self, r: Ray, rec: &HitRecord, attenuation: Vec3) -> Option<(Vec3, Ray)>;
}

#[derive(Debug)]
pub struct Lambertian {
    albedo: Vec3,
}

impl Scatter for Lambertian {
    fn scatter(&self, _ray: Ray, rec: &HitRecord, _attenuation: Vec3) -> Option<(Vec3, Ray)> {
        let target = rec.p() + rec.normal() + random::random_in_unit_sphere();
        Some((self.albedo, Ray::new(rec.p(), target - rec.p())))
    }
}

impl Lambertian {
    pub fn new(albedo: Vec3) -> Lambertian {
        Lambertian { albedo }
    }
}

fn reflect(v: Vec3, n: Vec3) -> Vec3 {
    v.normalize() - n * 2 * v.dot(n)
}

fn refract(v: Vec3, n: Vec3, ni_over_nt: f64) -> Option<Vec3> {
    let uv = v.normalize();
    let dt = uv.dot(n);
    let discriminant = 1.0 - ni_over_nt * ni_over_nt * (1.0 - dt * dt);
    if discriminant <= 0. {
        return None;
    }
    Some((uv - n * dt) * ni_over_nt - n * discriminant.sqrt())
}

fn schlick(cosine: f64, ref_idx: f64) -> f64 {
    let mut r0 = (1.0 - ref_idx) / (1.0 + ref_idx);
    r0 = r0 * r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powf(5.0)
}

#[derive(Debug)]
pub struct Metal {
    albedo: Vec3,
}

impl Scatter for Metal {
    fn scatter(&self, ray: Ray, rec: &HitRecord, _attenuation: Vec3) -> Option<(Vec3, Ray)> {
        let reflected = reflect(ray.dir(), rec.normal());
        let scattered = Ray::new(rec.p(), reflected);
        if scattered.dir().dot(rec.normal()) < 0.0 {
            return None;
        }
        Some((self.albedo, scattered))
    }
}

impl Metal {
    pub fn new(albedo: Vec3) -> Metal {
        Metal { albedo }
    }
}

#[derive(Debug)]
pub struct Dielectric {
    ref_idx: f64,
}

impl Dielectric {
    pub fn new(ref_idx: f64) -> Dielectric {
        Dielectric { ref_idx }
    }
}

impl Scatter for Dielectric {
    fn scatter(&self, r: Ray, rec: &HitRecord, _attenuation: Vec3) -> Option<(Vec3, Ray)> {
        let reflected = reflect(r.dir(), rec.normal());

        let (outward_normal, ni_over_nt, cosine) = if r.dir().dot(rec.normal()) > 0. {
            (
                -rec.normal(),
                self.ref_idx,
                self.ref_idx * r.dir().dot(rec.normal()) / r.dir().length(),
            )
        } else {
            (
                rec.normal(),
                1.0 / self.ref_idx,
                -r.dir().dot(rec.normal()) / r.dir().length(),
            )
        };

        let refracted = refract(r.dir(), outward_normal, ni_over_nt);

        let reflect_prob = if refracted.is_some() {
            schlick(cosine, self.ref_idx)
        } else {
            1.0
        };
        let mut rng = rand::rng();

        if rng.random::<f64>() < reflect_prob {
            return Some((Vec3::new(1, 1, 1), Ray::new(rec.p(), reflected)));
        } else {
            return Some((Vec3::new(1, 1, 1), Ray::new(rec.p(), refracted.unwrap())));
        }
    }
}
