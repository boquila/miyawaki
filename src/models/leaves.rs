//! Shared folded blades. The leaf outline, teeth and tip are independent
//! of the node that bears them. Width is a half-width vector.
use super::shapes::{Color, shade};
use crate::{
    catalog::{LeafMargin, LeafShape, Species},
    mesh::Mesh,
};
use glam::Vec3 as V;

pub(super) fn blade(m: &mut Mesh, s: &Species, root: V, tip: V, width: V, color: Color) {
    use LeafShape::*;
    let d = tip - root;
    let mut normal = d.cross(width).normalize_or_zero();
    if normal.y < 0. {
        normal = -normal;
    }
    let lift = normal * width.length() * 0.44;
    let ridge = root + d * 0.49 + lift;
    if let Some(vein) = s.leaf_vein {
        let w = width * 0.066;
        let mid = ridge + lift * 0.034;
        m.tri(root, mid - w, mid + w, vein);
        m.tri(mid - w, mid + w, tip, vein);
    }
    let profile = match s.leaf_shape {
        Heart => [(-0.06, 0.68), (0.28, 1.), (0.61, 0.78), (0.84, 0.39)],
        Round => [(0.12, 0.67), (0.38, 1.), (0.71, 0.96), (0.92, 0.57)],
        Lanceolate | Needle | Linear => [(0.14, 0.61), (0.39, 1.), (0.65, 0.74), (0.87, 0.32)],
        Strap => [(0.10, 0.69), (0.38, 1.), (0.73, 0.95), (0.93, 0.58)],
        _ => [(0.14, 0.58), (0.44, 0.97), (0.72, 0.91), (0.91, 0.49)],
    };
    let lobed = matches!(s.leaf_shape, Spiny | Lobed);
    let teeth = if lobed { 4 } else { s.leaf_teeth.min(4) };
    for side in [-1., 1.] {
        let w = width * side;
        let mut last = root;
        // Use the existing nine triangles per side for the coarse
        // silhouette. One crenation pair represents several on a real leaf.
        if matches!(
            s.leaf_margin,
            LeafMargin::PairedCrenate | LeafMargin::Biserrate
        ) {
            let rounded = s.leaf_margin == LeafMargin::PairedCrenate;
            let margin = if rounded {
                // A deeper notch separates each pair of rounded lobes.
                [
                    (0.08, 0.65),
                    (0.17, 0.76),
                    (0.27, 0.97),
                    (0.42, 0.88),
                    (0.54, 1.02),
                    (0.65, 0.93),
                    (0.76, 0.95),
                    (0.93, 0.48),
                ]
            } else {
                // Asymmetrical base and alternating major and minor teeth.
                [
                    (0.15, 0.89),
                    (0.19, 0.76),
                    (0.35, 1.01),
                    (0.37, 0.84),
                    (0.59, 1.04),
                    (0.58, 0.78),
                    (0.76, 0.73),
                    (0.73, 0.51),
                ]
            };
            for (j, (t, b)) in margin.into_iter().enumerate() {
                let asymmetry = if rounded { 0.016 } else { 0.071 };
                let t = t + side * asymmetry * (1. - t);
                let fold = if j % 2 == 0 { 0.13 } else { -0.06 };
                let edge = root + d * t + w * b + lift * (1.7 * t * (1. - t) + fold);
                m.tri(
                    ridge,
                    last,
                    edge,
                    shade(color, 0.87 + t * 0.23 + side * 0.08 + fold * 0.5),
                );
                last = edge;
            }
            m.tri(ridge, last, tip, shade(color, 1.12));
            continue;
        }
        for (i, (t, b)) in profile.into_iter().chain([(1., 0.)]).enumerate() {
            let ripple = if s.leaf_margin == LeafMargin::Undulate {
                if i % 2 == 0 { 0.37 } else { -0.37 }
            } else {
                0.
            };
            let edge = root + d * t + w * b + lift * (1.9 * t * (1. - t) + ripple * b);
            let tint = shade(color, 0.82 + t * 0.32 + side * 0.08);
            if s.leaf_margin == LeafMargin::Revolute && i == 2 {
                // The broad middle rolls furthest under the blade. Keep
                // this as one folded strip rather than a second leaf shell.
                let rim = -lift * 0.46 - w * 0.046;
                let underside = s.leaf_underside.unwrap_or(tint);
                m.quad(last, edge, edge + rim, last + rim, shade(underside, 0.82));
            }
            if i >= 1 && i <= teeth as usize {
                let tooth =
                    last.lerp(edge, 0.54) + w * if lobed { 0.41 } else { 0.125 } + d * 0.061;
                m.tri(ridge, last, tooth, tint);
                m.tri(ridge, tooth, edge, shade(tint, 1.08));
            } else {
                m.tri(ridge, last, edge, tint);
            }
            last = edge;
        }
        if s.apiculate {
            m.tri(
                tip - d * 0.055 + w * 0.22,
                tip - d * 0.08,
                tip + d * 0.14,
                shade(color, 1.11),
            );
        }
    }
}
