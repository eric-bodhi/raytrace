use rand::RngExt;

pub fn random_f32() -> f32 {
    let mut rng = rand::rng();
    rng.random_range(0.0..1.0) as f32
}
