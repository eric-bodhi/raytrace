//! Sphere primitive (book §5–6).

use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;
use crate::vec3::Point3;

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    center: Point3,
    radius: f32,
}

impl Sphere {
    pub fn new(center: Point3, radius: f32) -> Self {
        Self {
            center,
            radius: radius.max(0.0),
        }
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord> {
        // Solve |origin + t*dir - center|^2 = r^2 using the simplified
        // quadratic from §6.2 (b = -2h).
        let oc = self.center - ray.origin();
        let a = ray.direction().length_squared();
        let h = ray.direction().dot(&oc);
        let c = oc.length_squared() - self.radius * self.radius;

        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let sqrtd = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (h - sqrtd) / a;
        if !ray_t.surrounds(root) {
            root = (h + sqrtd) / a;
            if !ray_t.surrounds(root) {
                return None;
            }
        }

        let point = ray.at(root);
        let outward_normal = (point - self.center) / self.radius;
        Some(HitRecord::new(ray, point, outward_normal, root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::Vec3;

    const ANY_T: Interval = Interval::new(0.0, f32::INFINITY);

    #[test]
    fn hit_from_outside() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5);
        let ray = Ray::new(Point3::default(), Vec3::new(0.0, 0.0, -1.0));
        let rec = sphere.hit(&ray, ANY_T).expect("should hit");
        assert_eq!(rec.t, 0.5);
        assert!(rec.front_face);
        assert_eq!(rec.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn hit_from_inside_flips_normal() {
        let sphere = Sphere::new(Point3::default(), 1.0);
        let ray = Ray::new(Point3::default(), Vec3::new(1.0, 0.0, 0.0));
        let rec = sphere.hit(&ray, ANY_T).expect("should hit");
        assert_eq!(rec.t, 1.0);
        assert!(!rec.front_face);
        assert_eq!(rec.normal, Vec3::new(-1.0, 0.0, 0.0));
    }

    #[test]
    fn miss() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5);
        let ray = Ray::new(Point3::default(), Vec3::new(0.0, 1.0, 0.0));
        assert!(sphere.hit(&ray, ANY_T).is_none());
    }

    #[test]
    fn sphere_behind_ray_is_ignored() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, 1.0), 0.5);
        let ray = Ray::new(Point3::default(), Vec3::new(0.0, 0.0, -1.0));
        assert!(sphere.hit(&ray, ANY_T).is_none());
    }
}
