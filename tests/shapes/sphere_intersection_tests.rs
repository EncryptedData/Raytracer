use approx::assert_relative_eq;
use glam::Vec3;
use raytracer::ray::Ray;
use raytracer::shapes::shape::Shape;
use raytracer::shapes::sphere::Sphere;

const RADIUS: f32 = 1.0;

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

    assert_relative_eq!(-RADIUS, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.y);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(1.0, intersection.start_normal.x);
    assert_relative_eq!(0.0, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-1.0, intersection.end_normal.x);
    assert_relative_eq!(0.0, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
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

    assert_relative_eq!(-RADIUS, intersection.end_pos.y);
    assert_relative_eq!(0.0, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(0.0, intersection.start_normal.x);
    assert_relative_eq!(1.0, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(0.0, intersection.end_normal.x);
    assert_relative_eq!(-1.0, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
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

    assert_relative_eq!(-RADIUS, intersection.end_pos.z);
    assert_relative_eq!(0.0, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.y);

    assert_relative_eq!(0.0, intersection.start_normal.x);
    assert_relative_eq!(0.0, intersection.start_normal.y);
    assert_relative_eq!(1.0, intersection.start_normal.z);

    assert_relative_eq!(0.0, intersection.end_normal.x);
    assert_relative_eq!(0.0, intersection.end_normal.y);
    assert_relative_eq!(-1.0, intersection.end_normal.z);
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

    assert_relative_eq!(RADIUS, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.y);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(-1.0, intersection.start_normal.x);
    assert_relative_eq!(0.0, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(1.0, intersection.end_normal.x);
    assert_relative_eq!(0.0, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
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

    assert_relative_eq!(RADIUS, intersection.end_pos.y);
    assert_relative_eq!(0.0, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(0.0, intersection.start_normal.x);
    assert_relative_eq!(-1.0, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(0.0, intersection.end_normal.x);
    assert_relative_eq!(1.0, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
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

    assert_relative_eq!(RADIUS, intersection.end_pos.z);
    assert_relative_eq!(0.0, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.y);

    assert_relative_eq!(0.0, intersection.start_normal.x);
    assert_relative_eq!(0.0, intersection.start_normal.y);
    assert_relative_eq!(-1.0, intersection.start_normal.z);

    assert_relative_eq!(0.0, intersection.end_normal.x);
    assert_relative_eq!(0.0, intersection.end_normal.y);
    assert_relative_eq!(1.0, intersection.end_normal.z);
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

    assert_relative_eq!(-radius, intersection.end_pos.x);
    assert_relative_eq!(0.0, intersection.end_pos.y);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(1.0, intersection.start_normal.x);
    assert_relative_eq!(0.0, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-1.0, intersection.end_normal.x);
    assert_relative_eq!(0.0, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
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

    assert_relative_eq!(-expected_point, intersection.end_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(-expected_point, intersection.end_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(expected_point, intersection.start_normal.x);
    assert_relative_eq!(expected_point, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-expected_point, intersection.end_normal.x);
    assert_relative_eq!(-expected_point, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
}

#[test]
fn neg_xy_axis_works() {
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    let ray_origin = Vec3::new(-2.0, -2.0, 0.0);
    let ray = Ray::new(&ray_origin, &-ray_origin);

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    // The closes point on the unit sphere to the ray_orgin
    let expected_point = -f32::sqrt(2.0) / 2.0;
    assert_relative_eq!(expected_point, intersection.start_pos.x);
    assert_relative_eq!(expected_point, intersection.start_pos.y);
    assert_relative_eq!(0.0, intersection.start_pos.z);

    assert_relative_eq!(-expected_point, intersection.end_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(-expected_point, intersection.end_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(expected_point, intersection.start_normal.x);
    assert_relative_eq!(expected_point, intersection.start_normal.y);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-expected_point, intersection.end_normal.x);
    assert_relative_eq!(-expected_point, intersection.end_normal.y);
    assert_relative_eq!(0.0, intersection.end_normal.z);
}

#[test]
fn off_axis_align_works() {
    let sphere_position = Vec3::new(-1.1, -2.2, -3.3);
    let sphere = Sphere::new(&sphere_position, RADIUS);

    let ray_origin = sphere_position + Vec3::new(2.0, 0.0, 0.0);
    let ray = Ray::new(&ray_origin, &(sphere_position - ray_origin));

    let result = sphere.intersect(&ray);
    assert!(result.is_some());

    let intersection = result.unwrap();
    let expected_intersection_point = sphere_position + Vec3::new(1.0, 0.0, 0.0);

    assert_relative_eq!(intersection.start_pos.x, expected_intersection_point.x);
    assert_relative_eq!(intersection.start_pos.y, expected_intersection_point.y);
    assert_relative_eq!(intersection.start_pos.z, expected_intersection_point.z);

    assert_relative_eq!(intersection.end_pos.x, expected_intersection_point.x - (RADIUS * 2.0));
    assert_relative_eq!(intersection.end_pos.y, expected_intersection_point.y);
    assert_relative_eq!(intersection.end_pos.z, expected_intersection_point.z);

    assert_relative_eq!(intersection.start_normal.x, 1.0);
    assert_relative_eq!(intersection.start_normal.y, 0.0);
    assert_relative_eq!(intersection.start_normal.z, 0.0);

    assert_relative_eq!(intersection.end_normal.x, -1.0);
    assert_relative_eq!(intersection.end_normal.y, 0.0);
    assert_relative_eq!(intersection.end_normal.z, 0.0);
}

#[test]
fn glancing_hit_at_45_degrees() {
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Offset the ray above the center by cos(angle) so it grazes the side of
    // the sphere at a 45 degree angle off the surface instead of head on
    let angle = f32::to_radians(45.0);
    let ray_origin = Vec3::new(2.0, f32::cos(angle), 0.0);
    let ray = Ray::new(&ray_origin, &Vec3::new(-1.0, 0.0, 0.0));

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    // The ray enters at (sin, cos, 0) on the unit circle and exits mirrored
    // across the y axis at (-sin, cos, 0)
    let expected_x = f32::sin(angle);
    let expected_y = f32::cos(angle);

    assert_relative_eq!(expected_x, intersection.start_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_pos.z);

    assert_relative_eq!(-expected_x, intersection.end_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(expected_x, intersection.start_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-expected_x, intersection.end_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_normal.z);
}

#[test]
fn glancing_hit_at_30_degrees() {
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Offset the ray above the center by cos(angle) so it grazes the side of
    // the sphere at a 30 degree angle off the surface instead of head on
    let angle = f32::to_radians(30.0);
    let ray_origin = Vec3::new(2.0, f32::cos(angle), 0.0);
    let ray = Ray::new(&ray_origin, &Vec3::new(-1.0, 0.0, 0.0));

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    // The ray enters at (sin, cos, 0) on the unit circle and exits mirrored
    // across the y axis at (-sin, cos, 0)
    let expected_x = f32::sin(angle);
    let expected_y = f32::cos(angle);

    assert_relative_eq!(expected_x, intersection.start_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_pos.z);

    assert_relative_eq!(-expected_x, intersection.end_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(expected_x, intersection.start_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-expected_x, intersection.end_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_normal.z);
}

#[test]
fn glancing_hit_at_15_degrees() {
    let sphere = Sphere::new(&Vec3::ZERO, RADIUS);

    // Offset the ray above the center by cos(angle) so it grazes the side of
    // the sphere at a 15 degree angle off the surface instead of head on
    let angle = f32::to_radians(15.0);
    let ray_origin = Vec3::new(2.0, f32::cos(angle), 0.0);
    let ray = Ray::new(&ray_origin, &Vec3::new(-1.0, 0.0, 0.0));

    let result = sphere.intersect(&ray);
    assert!(result.is_some());
    let intersection = result.unwrap();

    // The ray enters at (sin, cos, 0) on the unit circle and exits mirrored
    // across the y axis at (-sin, cos, 0)
    let expected_x = f32::sin(angle);
    let expected_y = f32::cos(angle);

    assert_relative_eq!(expected_x, intersection.start_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_pos.z);

    assert_relative_eq!(-expected_x, intersection.end_pos.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_pos.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_pos.z);

    assert_relative_eq!(expected_x, intersection.start_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.start_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.start_normal.z);

    assert_relative_eq!(-expected_x, intersection.end_normal.x, epsilon = 1.0e-6);
    assert_relative_eq!(expected_y, intersection.end_normal.y, epsilon = 1.0e-6);
    assert_relative_eq!(0.0, intersection.end_normal.z);
}