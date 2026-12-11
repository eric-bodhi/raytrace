//! A ray `P(t) = origin + t * direction` (book §4).

use crate::vec3::{Point3, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    origin: Point3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Self {
        Self { origin, direction }
    }

    pub fn origin(&self) -> Point3 {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    /// The point `t` units of `direction` along the ray (the book's `at`).
    pub fn at(&self, t: f32) -> Point3 {
        self.origin + t * self.direction
    }
}
