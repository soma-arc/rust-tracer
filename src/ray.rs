use crate::vec3::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    origin: Vec3,
    dir: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, dir: Vec3) -> Ray {
        Ray { origin, dir }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn dir(&self) -> Vec3 {
        self.dir
    }

    pub fn at<T>(&self, t: T) -> Vec3
    where
        T: Into<f64>,
    {
        self.origin + self.dir * t.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Vec3;

    fn make_ray() -> Ray {
        Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0))
    }

    #[test]
    fn test_at_zero() {
        let r = make_ray();
        assert_eq!(r.at(0.0), Vec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_at_one() {
        let r = make_ray();
        assert_eq!(r.at(1.0), Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_at_scalar() {
        let r = make_ray();
        assert_eq!(r.at(3.0), Vec3::new(3.0, 0.0, 0.0));
    }

    #[test]
    fn test_at_negative() {
        let r = make_ray();
        assert_eq!(r.at(-1.0), Vec3::new(-1.0, 0.0, 0.0));
    }

    #[test]
    fn test_origin() {
        let r = make_ray();
        assert_eq!(r.origin(), Vec3::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_dir() {
        let r = make_ray();
        assert_eq!(r.dir(), Vec3::new(1.0, 0.0, 0.0));
    }
}
