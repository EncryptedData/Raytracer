use glam::Vec3;
use crate::aabb::AABB;
use crate::intersection::Intersection;
use crate::ray::Ray;
use crate::shapes::shape::Shape;

pub struct Sphere {
    center: Vec3,
    radius: f32,
    radius_squared: f32,
}

impl Sphere {
    pub fn new(center: &Vec3, radius: f32) -> Self {
        Sphere {
            center: center.clone(),
            radius,
            radius_squared: radius * radius,
        }
    }
}

impl Shape for Sphere {
    fn get_aabb(&self) -> AABB {
        AABB {
            a: self.center - self.radius,
            b: self.center + self.radius
        }
    }

    #[allow(non_snake_case)]
    fn intersect(&self, ray: &Ray) -> Option<Intersection> {
        // Get a vector pointing to the center of the Sphere from the ray
        let L = self.center - ray.get_point();

        // How much of the ray is pointing towards the Sphere
        let tca = L.dot(ray.get_direction().clone());

        // The ray isn't
        if tca < 0.0 {
            return None;
        }

        // Form a right triangle between the center of the sphere
        // the Ray origin and the diameter of the sphere
        let d = f32::sqrt(L.dot(L) - (tca * tca));

        // Our direction misses the sphere's diameter
        if d < 0.0 {
            return None;
        }

        // Calculate where we intersect the Sphere
        let thc = f32::sqrt(self.radius_squared - (d * d));
        let t0 = tca - thc;
        let t1 = tca + thc;

        let p0 = ray.get_point_on_ray(t0);
        let p1 = ray.get_point_on_ray(t1);

        // Calculate the normals of the intersection.
        let start_normal = (p0 - self.center).normalize();
        let end_normal = (p1 - self.center).normalize();

        Some(Intersection{
            start_pos: p0,
            start_normal,
            end_pos: p1,
            end_normal
        })
    }

    fn is_finite_shape(&self) -> bool {
        self.center.is_finite() && self.radius.is_finite()
    }
}