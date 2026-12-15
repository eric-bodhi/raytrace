//! Camera: builds primary rays and renders the image (book §7).

use std::io::{self, Write};

use crate::hittable::Hittable;
use crate::interval::Interval;
use crate::random::random_f32;
use crate::ray::Ray;
use crate::vec3::{Color, Point3, Vec3};

pub struct Camera {
    image_width: u32,
    image_height: u32,
    center: Point3,
    /// Location of pixel (0, 0).
    pixel00_loc: Point3,
    /// Offset from one pixel to the next one to the right.
    pixel_delta_u: Vec3,
    /// Offset from one pixel to the next one below.
    pixel_delta_v: Vec3,

    pub samples_per_pixel: u8,
}

impl Camera {
    pub fn new(aspect_ratio: f32, image_width: u32) -> Self {
        // Image height from the aspect ratio, but at least 1 pixel.
        let image_height = ((image_width as f32 / aspect_ratio) as u32).max(1);

        let center = Point3::new(0.0, 0.0, 0.0);

        // Viewport dimensions. Use the real image ratio, not `aspect_ratio`,
        // since `image_height` was rounded to an integer.
        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (image_width as f32 / image_height as f32);

        // Vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // Pixel-to-pixel spacing.
        let pixel_delta_u = viewport_u / image_width as f32;
        let pixel_delta_v = viewport_v / image_height as f32;

        // Upper-left corner of the viewport, and the center of its first pixel.
        let viewport_upper_left =
            center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        let samples_per_pixel: u8 = 10;
        Self {
            image_width,
            image_height,
            center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            samples_per_pixel,
        }
    }

    pub fn get_ray(&self, i: i32, j: i32) -> Ray {
        let offset = self.sample_square();
        let pixel_sample = self.pixel00_loc
            + ((i as f32 + offset.x()) * self.pixel_delta_u)
            + ((j as f32 + offset.y()) * self.pixel_delta_v);

        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    pub fn sample_square(&self) -> Vec3 {
        Vec3::new(random_f32() - 0.5, random_f32() - 0.5, 0f32)
    }
    /// Render `world` as a plain-text PPM (P3) image into `out`.
    /// Progress is reported on stderr.
    pub fn render(&self, world: &dyn Hittable, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "P3\n{} {}\n255", self.image_width, self.image_height)?;

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {:<6}", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                // not needed for loop but I like it for understanding
                for _sample in 0..self.samples_per_pixel {
                    let r = self.get_ray(i as i32, j as i32);
                    pixel_color += ray_color(&r, world);
                }
                write_color(out, pixel_color / self.samples_per_pixel as f32)?;
            }
        }

        eprintln!("\rDone.                       ");
        Ok(())
    }
}

/// Color seen along `ray`: surface normal if it hits something, else the sky.
fn ray_color(ray: &Ray, world: &dyn Hittable) -> Color {
    if let Some(rec) = world.hit(ray, Interval::new(0.0, f32::INFINITY)) {
        return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
    }

    // Sky: lerp from white (bottom) to blue (top) based on the ray's height.
    let unit_direction = ray.direction().unit_vector();
    let a = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

/// Write one pixel as `r g b` bytes in 0..=255.
fn write_color(out: &mut impl Write, color: Color) -> io::Result<()> {
    // Keep each channel in [0, 0.999] so it maps to 0..=255 after scaling.
    const INTENSITY: Interval = Interval::new(0.0, 0.999);
    let [r, g, b] = color.to_array().map(|c| (256.0 * INTENSITY.clamp(c)) as u8);
    writeln!(out, "{r} {g} {b}")
}
