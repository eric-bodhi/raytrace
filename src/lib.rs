//! A Rust implementation of *Ray Tracing in One Weekend*.
//!
//! Module map (roughly in book order):
//! - [`vec3`]          — `Vec3`, `Point3`, `Color`           (§3)
//! - [`ray`]           — `Ray`                               (§4)
//! - [`hittable`]      — `Hittable` trait, `HitRecord`       (§6.3–6.4)
//! - [`sphere`]        — `Sphere`                            (§5–6)
//! - [`hittable_list`] — `HittableList`                      (§6.5)
//! - [`interval`]      — `Interval`                          (§6.8)
//! - [`camera`]        — `Camera`, rendering, color output   (§7)

pub mod camera;
pub mod hittable;
pub mod hittable_list;
pub mod interval;
pub mod random;
pub mod ray;
pub mod sphere;
pub mod vec3;
