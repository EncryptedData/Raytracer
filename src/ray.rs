use glam::Vec3;

pub struct Ray {
    point: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(point: &Vec3, direction: &Vec3) -> Self {
        Ray {
            point: point.clone(),
            direction: direction.normalize(),
        }
    }
}