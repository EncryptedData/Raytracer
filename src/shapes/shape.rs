use crate::aabb::AABB;
use crate::intersection::Intersection;
use crate::ray::Ray;

pub trait Shape {
    fn get_aabb(&self) -> AABB;

    fn intersect(&self, ray: &Ray) -> Option<Intersection>;
    
    fn is_finite_shape(&self) -> bool;
}