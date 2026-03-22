use core::f64;
use rand::RngExt;
use rand::rand_core::utils::Word;
use rust_tracer::Camera;
use rust_tracer::Ray;
use rust_tracer::Sphere;
use rust_tracer::Vec3;
use rust_tracer::hit_record;
use rust_tracer::hit_record::HittableList;
use rust_tracer::material;
use rust_tracer::material::Lambertian;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Arc;

fn color(ray: Ray, world: &impl hit_record::Hit, depth: u32) -> Vec3 {
    if let Some(rec) = world.hit(ray, 0.0001, f64::MAX) {
        let attenuation = Vec3::new(1, 1, 1);
        if let Some((attenuation, scattered)) = rec.material().scatter(ray, &rec, attenuation)
            && depth < 50
        {
            return attenuation * color(scattered, world, depth + 1);
        } else {
            return Vec3::new(0, 0, 0);
        }
    }

    let unit = ray.dir().normalize();
    let t = 0.5 * unit.y + 1.0;
    Vec3::new(1, 1, 1) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn random_scene() -> HittableList {
    let n = 500;
    let mut list: Vec<Box<dyn hit_record::Hit>> = Vec::with_capacity(n + 1);
    let mut rng = rand::rng();
    list.push(Box::new(Sphere::new(
        Vec3::new(0, -1000, 0),
        1000.0,
        Arc::new(Lambertian::new(Vec3::new(0.5, 0.5, 0.5))),
    )));
    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = rng.random::<f64>();
            let center = Vec3::new(
                a as f64 + 0.9 + rng.random::<f64>(),
                0.2,
                b as f64 + 0.9 * rng.random::<f64>(),
            );
            if (center - Vec3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    list.push(Box::new(Sphere::new(
                        center,
                        0.2,
                        Arc::new(Lambertian::new(Vec3::new(
                            rng.random::<f64>() * rng.random::<f64>(),
                            rng.random::<f64>() * rng.random::<f64>(),
                            rng.random::<f64>() * rng.random::<f64>(),
                        ))),
                    )));
                } else if choose_mat < 0.95 {
                    list.push(Box::new(Sphere::new(
                        center,
                        0.2,
                        Arc::new(material::Metal::new(Vec3::new(
                            0.5 * (1.0 + rng.random::<f64>()),
                            0.5 * (1.0 + rng.random::<f64>()),
                            0.5 * (1.0 + rng.random::<f64>()),
                        ))),
                    )));
                } else {
                    list.push(Box::new(Sphere::new(
                        center,
                        0.2,
                        Arc::new(material::Dielectric::new(1.5)),
                    )));
                }
            }
        }
    }
    list.push(Box::new(Sphere::new(
        Vec3::new(-4, 1, 0),
        1.0,
        Arc::new(material::Lambertian::new(Vec3::new(0.4, 0.2, 0.1))),
    )));
    list.push(Box::new(Sphere::new(
        Vec3::new(4, 1, 0),
        1.0,
        Arc::new(material::Metal::new(Vec3::new(0.7, 0.6, 0.5))),
    )));
    list.push(Box::new(Sphere::new(
        Vec3::new(0, 1, 0),
        1.0,
        Arc::new(material::Dielectric::new(1.5)),
    )));
    HittableList::new(list)
}

fn main() {
    let nx = 640;
    let ny = 480;
    let ns = 10;
    let file = File::create("image.ppm").expect("Failed to create a file");
    let mut writer = BufWriter::new(file);
    let mut rng = rand::rng();

    let look_from = Vec3::new(13, 2, 3);
    let look_at = Vec3::new(0, 0, 0);
    let dist_to_focus = (look_from - look_at).length();
    let aperture = 0.1;
    let camera = Camera::new(
        look_from,
        look_at,
        Vec3::new(0, 1, 0),
        20.0,
        nx as f64 / ny as f64,
        aperture,
        dist_to_focus,
    );

    let world = random_scene();
    // let world = HittableList::new(vec![
    //     Box::new(Sphere::new(
    //         Vec3::new(0, 0, -1),
    //         0.5,
    //         Arc::new(material::Lambertian::new(Vec3::new(0.8, 0.3, 0.3))),
    //     )),
    //     Box::new(Sphere::new(
    //         Vec3::new(0.0, -100.5, -1.0),
    //         100.0,
    //         Arc::new(material::Lambertian::new(Vec3::new(0.8, 0.8, 0.0))),
    //     )),
    //     Box::new(Sphere::new(
    //         Vec3::new(1, 0, -1),
    //         0.5,
    //         Arc::new(material::Metal::new(Vec3::new(0.8, 0.6, 0.2))),
    //     )),
    //     Box::new(Sphere::new(
    //         Vec3::new(-1, 0, -1),
    //         0.5,
    //         Arc::new(material::Dielectric::new(1.5)),
    //     )),
    //     Box::new(Sphere::new(
    //         Vec3::new(-1, 0, -1),
    //         -0.45,
    //         Arc::new(material::Dielectric::new(1.5)),
    //     )),
    // ]);

    writeln!(writer, "P3\n{} {}\n255", nx, ny).expect("Failed to write a line");
    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut col = Vec3::new(0, 0, 0);
            for _s in 0..ns {
                let u = (i as f64 + rng.random::<f64>()) as f64 / nx as f64;
                let v = (j as f64 + rng.random::<f64>()) as f64 / ny as f64;
                let r = camera.ray(u as f64, v as f64);
                col += color(r, &world, 0);
            }
            col = col / ns as f64;
            writeln!(
                writer,
                "{} {} {}",
                (255.99 * col.x.sqrt()) as u32,
                (255.99 * col.y.sqrt()) as u32,
                (255.99 * col.z.sqrt()) as u32
            )
            .expect("Failed to write a line");
        }
    }
}
