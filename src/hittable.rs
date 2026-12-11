//! The `Hittable` trait and the hit record it returns (book §6.3–6.4).

use crate::interval::Interval;
use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct HitRecord {
    pub point: Point3,
    /// Unit-length surface normal, always pointing *against* the incoming ray.
    pub normal: Vec3,
    pub t: f32,
    /// `true` if the ray hit the outside of the surface.
    pub front_face: bool,
}

impl HitRecord {
    /// Build a hit record, orienting the normal against the ray.
    ///
    /// This is the book's `set_face_normal`. `outward_normal` must be unit length.
    pub fn new(ray: &Ray, point: Point3, outward_normal: Vec3, t: f32) -> Self {
        let front_face = ray.direction().dot(&outward_normal) < 0.0;
        let normal = if front_face {
            outward_normal
        } else {
            -outward_normal
        };
        Self {
            point,
            normal,
            t,
            front_face,
        }
    }
}

pub trait Hittable {
    /// The closest hit with `t` strictly inside `ray_t`, if any.
    fn hit(&self, ray: &Ray, ray_t: Interval) -> Option<HitRecord>;
}
