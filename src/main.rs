use std::fs::File;
use std::io::{self, Write};

mod ray;
mod vec3;

fn write_color(image_file: &mut File, color: &vec3::Vec3) -> std::io::Result<()> {
    let [red, green, blue] = (*color * 255.999).to_array();
    write!(
        image_file,
        "{} {} {} ",
        red as i32, green as i32, blue as i32
    )
}

fn ray_color(ray: &ray::Ray) -> vec3::Vec3 {
    let sphere_center = vec3::Vec3::new(0f32, 0f32, -1f32);
    let sphere_radius = 0.5;

    // where the sphere hits
    let hit_distance = sphere_hit_distance(&sphere_center, sphere_radius, ray);
    // stops the sphere from showing if behind you
    if hit_distance > 0.0 {
        let surface_normal = (ray.point_at(hit_distance) - sphere_center).unit_vector();
        return vec3::Vec3::new(
            surface_normal.get_x() + 1.0,
            surface_normal.get_y() + 1.0,
            surface_normal.get_z() + 1.0,
        ) * 0.5;
    }

    let unit_direction = ray.direction().unit_vector();
    let blend = (unit_direction.get_y() + 1.0) * 0.5;

    let white = vec3::Vec3::new(1.0, 1.0, 1.0);
    let sky_blue = vec3::Vec3::new(0.5, 0.7, 1.0);
    (1.0 - blend) * white + blend * sky_blue
}

// remember that when the discrimant is 0 there is one solution of a quadratic
// when it's > 0 there are 2, here any solution means it's touching the sphere
fn sphere_hit_distance(center: &vec3::Vec3, radius: f32, ray: &ray::Ray) -> f32 {
    let direction = ray.direction();
    let origin_to_center = *center - *ray.origin();

    let direction_length_squared = direction.dot(direction);
    let direction_toward_center = direction.dot(&origin_to_center);
    let center_distance_squared = origin_to_center.dot(&origin_to_center);

    let a = direction_length_squared;
    let b = -2.0 * direction_toward_center;
    let c = center_distance_squared - radius * radius;

    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0f32 {
        return -1.0;
    }
    let nearer_root = (-b - discriminant.sqrt()) / (2.0 * a);
    nearer_root
}

fn main() -> io::Result<()> {
    let mut image_file = File::create("output.ppm")?;

    let aspect_ratio: f32 = 16.0 / 9.0;
    let image_width = 400;

    let mut image_height = (image_width as f32 / aspect_ratio) as i32;
    image_height = if image_height < 1 { 1 } else { image_height };
    let focal_length: f32 = 1.0;
    let camera_center = vec3::Vec3::new(0f32, 0f32, 0f32);

    let viewport_height: f32 = 2.0;
    let viewport_width = viewport_height * (image_width as f32 / image_height as f32);

    let viewport_left_to_right = vec3::Vec3::new(viewport_width, 0f32, 0f32);
    let viewport_top_to_bottom = vec3::Vec3::new(0f32, -viewport_height, 0f32);

    let pixel_step_right = viewport_left_to_right / image_width as f32;
    let pixel_step_down = viewport_top_to_bottom / image_height as f32;

    let viewport_upper_left = camera_center
        - vec3::Vec3::new(0f32, 0f32, focal_length)
        - viewport_left_to_right / 2.0
        - viewport_top_to_bottom / 2.0;

    let first_pixel_center = viewport_upper_left + (pixel_step_right + pixel_step_down) * 0.5;

    writeln!(image_file, "P3\n{image_width} {image_height}\n255")?;

    for row in 0..image_height {
        for column in 0..image_width {
            let pixel_center = first_pixel_center
                + (pixel_step_right * column as f32)
                + (pixel_step_down * row as f32);
            let ray_direction = pixel_center - camera_center;
            let ray = ray::Ray::new(&camera_center, &ray_direction);

            let pixel_color = ray_color(&ray);
            write_color(&mut image_file, &pixel_color)?;
        }
        writeln!(image_file)?;
    }
    Ok(())
}
