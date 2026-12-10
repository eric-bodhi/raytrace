use std::ops::{Add, Div, Index, IndexMut, Mul, Sub};

#[derive(Clone, Copy)]
pub struct Vec3 {
    components: [f32; 3],
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 {
            components: [x, y, z],
        }
    }

    pub fn get_x(&self) -> f32 {
        self.components[0]
    }

    pub fn get_y(&self) -> f32 {
        self.components[1]
    }

    pub fn get_z(&self) -> f32 {
        self.components[2]
    }

    pub fn to_array(self) -> [f32; 3] {
        self.components
    }

    pub fn length(&self) -> f32 {
        (self.get_x().powi(2) + self.get_y().powi(2) + self.get_z().powi(2)).sqrt()
    }

    pub fn unit_vector(self) -> Self {
        self / self.length()
    }

    pub fn dot(&self, other: &Vec3) -> f32 {
        let componentwise_product = *self * *other;
        componentwise_product[0] + componentwise_product[1] + componentwise_product[2]
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(
            self.get_x() + other.get_x(),
            self.get_y() + other.get_y(),
            self.get_z() + other.get_z(),
        )
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(
            self.get_x() - other.get_x(),
            self.get_y() - other.get_y(),
            self.get_z() - other.get_z(),
        )
    }
}

impl Mul for Vec3 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(
            self.get_x() * other.get_x(),
            self.get_y() * other.get_y(),
            self.get_z() * other.get_z(),
        )
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Self::new(
            self.get_x() * scalar,
            self.get_y() * scalar,
            self.get_z() * scalar,
        )
    }
}

impl Mul<Vec3> for f32 {
    type Output = Vec3;
    fn mul(self, vector: Vec3) -> Vec3 {
        vector * self
    }
}

impl Div for Vec3 {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        Self::new(
            self.get_x() / other.get_x(),
            self.get_y() / other.get_y(),
            self.get_z() / other.get_z(),
        )
    }
}

impl Div<f32> for Vec3 {
    type Output = Self;
    fn div(self, scalar: f32) -> Self {
        Self::new(
            self.get_x() / scalar,
            self.get_y() / scalar,
            self.get_z() / scalar,
        )
    }
}

impl Index<usize> for Vec3 {
    type Output = f32;

    fn index(&self, index: usize) -> &Self::Output {
        &self.components[index]
    }
}

impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.components[index]
    }
}
