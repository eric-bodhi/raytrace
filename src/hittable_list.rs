//! A collection of hittable objects (book §6.5).

use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::ray::Ray;

#[derive(Default)]
pub struct HittableList {
    objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, object: impl Hittable + 'static) {
        self.objects.push(Box::new(object));
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }
}

impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord> {
        let mut closest_so_far = ray_t.max;
        let mut result = None;

        for object in &self.objects {
            if let Some(rec) = object.hit(ray, Interval::new(ray_t.min, closest_so_far)) {
                closest_so_far = rec.t;
                result = Some(rec);
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sphere::Sphere;
    use crate::vec3::{Point3, Vec3};

    #[test]
    fn returns_closest_hit_regardless_of_order() {
        let mut world = HittableList::new();
        world.add(Sphere::new(Point3::new(0.0, 0.0, -5.0), 0.5)); // far
        world.add(Sphere::new(Point3::new(0.0, 0.0, -2.0), 0.5)); // near

        let ray = Ray::new(Point3::default(), Vec3::new(0.0, 0.0, -1.0));
        let rec = world.hit(&ray, Interval::new(0.0, f32::INFINITY)).unwrap();
        assert_eq!(rec.t, 1.5);
    }

    #[test]
    fn empty_list_misses() {
        let mut world = HittableList::new();
        world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
        world.clear();
        let ray = Ray::new(Point3::default(), Vec3::new(0.0, 0.0, -1.0));
        assert!(world.hit(&ray, Interval::UNIVERSE).is_none());
    }
}
