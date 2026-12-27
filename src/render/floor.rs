//! Apple's software GL can drop most of the site when a floor triangle
//! crosses the eye. Clip the rectangle before submitting it in Walk. Its
//! intersection with six half-spaces has at most ten corners, even for
//! a kilometre-wide site. The same shader still handles paths and soil.
use crate::{mesh::Vertex, planting::Site};
use glam::{DVec4, Mat4, dvec4};

pub(super) fn visible(vp: Mat4, site: Site, color: f32) -> ([Vertex; 10], usize) {
    let (a, b) = (site.x() as f64, site.z() as f64);
    let mut polygon = [DVec4::ZERO; 10];
    polygon[..4].copy_from_slice(&[
        dvec4(-a, 0., b, 1.),
        dvec4(a, 0., b, 1.),
        dvec4(a, 0., -b, 1.),
        dvec4(-a, 0., -b, 1.),
    ]);
    let mut count = 4;
    let [x, y, z, w] = vp
        .as_dmat4()
        .transpose()
        .to_cols_array_2d()
        .map(DVec4::from);
    for plane in [w + x, w - x, w + y, w - y, w + z, w - z] {
        let mut next = [DVec4::ZERO; 10];
        let mut n = 0;
        let mut last = polygon[count - 1];
        let mut d = last.dot(plane);
        for &p in &polygon[..count] {
            let e = p.dot(plane);
            if d * e < 0. {
                next[n] = last.lerp(p, d / (d - e));
                n += 1;
            }
            if e >= 0. {
                next[n] = p;
                n += 1;
            }
            last = p;
            d = e;
        }
        polygon = next;
        count = n;
        if count < 3 {
            count = 0;
            break;
        }
    }
    (polygon.map(|p| [p.x as f32, 0., p.z as f32, color]), count)
}
