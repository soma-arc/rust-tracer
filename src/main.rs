use rust_tracer::Ray;
use rust_tracer::Vec3;
use std::fs::File;
use std::io::{BufWriter, Write};

fn color(ray: Ray) -> Vec3 {
    let t = hit_sphere(Vec3::new(0, 0, -1), 0.5, ray);
    if t > 0. {
        let n = (ray.at(t) - Vec3::new(0, 0, -1)).normalize();
        return Vec3::new(n.x + 1.0, n.y + 1.0, n.z + 1.0) * 0.5;
    }
    let unit = ray.dir().normalize();
    let t = 0.5 * unit.y + 1.0;
    Vec3::new(1, 1, 1) * (1.0 - t) + Vec3::new(0.5, 0.7, 1.0) * t
}

fn hit_sphere(center: Vec3, radius: f64, r: Ray) -> f64 {
    let oc = r.origin() - center;
    let a = r.dir().dot(r.dir());
    let b = oc.dot(r.dir()) * 2.0;
    let c = oc.dot(oc) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0. {
        return -1.0;
    } else {
        return (-b - discriminant.sqrt()) / (2.0 * a);
    }
}

fn main() {
    let nx = 200;
    let ny = 100;
    let file = File::create("image.ppm").expect("Failed to create a file");
    let mut writer = BufWriter::new(file);

    let lower_left_corner = Vec3::new(-2, -1, -1);
    let horizontal = Vec3::new(4, 0, 0);
    let vertical = Vec3::new(0, 2, 0);
    let origin = Vec3::new(0, 0, 0);

    writeln!(writer, "P3\n{} {}\n255", nx, ny).expect("Failed to write a line");
    for j in (0..ny).rev() {
        for i in 0..nx {
            let u = i as f32 / nx as f32;
            let v = j as f32 / ny as f32;
            let r = Ray::new(origin, lower_left_corner + horizontal * u + vertical * v);
            let col = color(r);
            writeln!(
                writer,
                "{} {} {}",
                (255.99 * col.x) as u32,
                (255.99 * col.y) as u32,
                (255.99 * col.z) as u32
            )
            .expect("Failed to write a line");
        }
    }
}
