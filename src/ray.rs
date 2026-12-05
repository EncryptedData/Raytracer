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
    
    pub fn get_point(&self) -> &Vec3 {
        &self.point
    }
    
    pub fn get_direction(&self) -> &Vec3 {
        &self.direction
    }
    
    pub fn get_point_on_ray(&self, t: f32) -> Vec3 {
        self.point + (self.direction * t)
    }
}