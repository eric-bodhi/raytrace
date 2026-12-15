use std::fs::File;
use std::io::{self, BufWriter, Write};

use raytrace::camera::Camera;
use raytrace::hittable_list::HittableList;
use raytrace::sphere::Sphere;
use raytrace::vec3::Point3;

fn main() -> io::Result<()> {
    // World
    let mut world = HittableList::new();
    world.add(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5));
    world.add(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0));

    // Camera
    let mut camera = Camera::new(16.0 / 9.0, 400);
    camera.samples_per_pixel = 100;

    // Render
    let mut image_file = BufWriter::new(File::create("output.ppm")?);
    camera.render(&world, &mut image_file)?;
    image_file.flush()
}
