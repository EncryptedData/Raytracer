use glam::Vec3;
use raytracer::shapes::shape::Shape;
use raytracer::shapes::sphere::Sphere;

#[test]
fn is_finite_shape_true_when_finite_size() {
    let sphere = Sphere::new(&Vec3::ZERO, 1.0);

    assert!(sphere.is_finite_shape());
}

#[test]
fn is_finite_shape_false_when_center_is_nan() {
    let sphere = Sphere::new(&Vec3::NAN, 1.0);

    assert_eq!(sphere.is_finite_shape(), false);
}

#[test]
fn is_finite_shape_false_when_center_is_inf() {
    let sphere = Sphere::new(&Vec3::INFINITY, 1.0);

    assert_eq!(sphere.is_finite_shape(), false);
}

#[test]
fn is_finite_shape_false_when_center_is_neg_inf() {
    let sphere = Sphere::new(&Vec3::NEG_INFINITY, 1.0);

    assert_eq!(sphere.is_finite_shape(), false);
}

#[test]
fn is_finite_shape_false_when_radius_is_nan() {
    let sphere = Sphere::new(&Vec3::ZERO, f32::NAN);

    assert_eq!(sphere.is_finite_shape(), false);
}

#[test]
fn is_finite_shape_false_when_radius_is_inf() {
    let sphere = Sphere::new(&Vec3::ZERO, f32::INFINITY);

    assert_eq!(sphere.is_finite_shape(), false);
}

#[test]
fn is_finite_shape_false_when_radius_is_neg_inf() {
    let sphere = Sphere::new(&Vec3::ZERO, f32::NEG_INFINITY);

    assert_eq!(sphere.is_finite_shape(), false);
}