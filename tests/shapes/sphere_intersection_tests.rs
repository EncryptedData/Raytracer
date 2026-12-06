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
    let intersection = result.unwrap();

    assert_relative_eq!(RADIUS, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.z);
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
    let intersection = result.unwrap();

    assert_relative_eq!(RADIUS, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.z);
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
    let intersection = result.unwrap();

    assert_relative_eq!(RADIUS, intersection.start_pos.z);
    assert_relative_eq!(0.0, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.y);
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
    let intersection = result.unwrap();

    assert_relative_eq!(-RADIUS, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.z);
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
    let intersection = result.unwrap();

    assert_relative_eq!(-RADIUS, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.z);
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
    let intersection = result.unwrap();

    assert_relative_eq!(-RADIUS, intersection.start_pos.z);
    assert_relative_eq!(0.0, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.y);
}

#[test]
fn big_radius_test() {
    let radius = RADIUS * 100.0;
    let sphere = Sphere::new(&Vec3::ZERO, radius);

    let ray_origin = Vec3::new(radius + 1.0, 0.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    assert_relative_eq!(radius, intersection.start_pos.x);
    assert_relative_eq!(0.0, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.z);
}

#[test]
fn xy_axis_works() {
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    let ray_origin = Vec3::new(2.0, 2.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    // The closes point on the unit sphere to the ray_orgin
    let expected_point = f32::sqrt(2.0) / 2.0;
    assert_relative_eq!(expected_point, intersection.start_pos.x);
    assert_relative_eq!(expected_point, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.z);
}