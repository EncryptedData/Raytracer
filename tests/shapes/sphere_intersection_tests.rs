use approx::assert_relative_eq;
use glam::Vec3;
use raytracer::ray::Ray;
use raytracer::shapes::shape::Shape;
use raytracer::shapes::sphere::Sphere;

const RADIUS: f32 = 1.0;
const TWO: f32 = 2.0;

#[test]
fn x_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the x axis pointing towards origin
    let ray_origin = Vec3::new(2.0, 0.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(RADIUS, result.unwrap().start_pos.x);
}

#[test]
fn y_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the y axis pointing towards origin
    let ray_origin = Vec3::new(0.0, 2.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(RADIUS, result.unwrap().start_pos.y);
}

#[test]
fn z_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the z axis pointing towards origin
    let ray_origin = Vec3::new(0.0, 0.0, 2.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(RADIUS, result.unwrap().start_pos.z);
}

#[test]
fn neg_x_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the negative x axis pointing towards origin
    let ray_origin = Vec3::new(-2.0, 0.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(-RADIUS, result.unwrap().start_pos.x);
}

#[test]
fn neg_y_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the negative y axis pointing towards origin
    let ray_origin = Vec3::new(0.0, -2.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(-RADIUS, result.unwrap().start_pos.y);
}

#[test]
fn neg_z_axis_ray_into_sphere() {
    // Have a sphere at the center with a standard radius of one
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Make a on the negative z axis pointing towards origin
    let ray_origin = Vec3::new(0.0, 0.0, -2.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    assert_relative_eq!(-RADIUS, result.unwrap().start_pos.z);
}