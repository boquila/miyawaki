//! Paths and ponds are authored as control points. The editor, planting
//! exclusions, visitor placement and rendered mesh all sample the same curves.
use super::{Mesh, Site, vec3};
use crate::planting::{self, Point};
use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Gravel,
    Stone,
    Timber,
    Water,
}

impl Kind {
    pub(crate) fn height(self) -> f32 {
        match self {
            Self::Water => 0.006,
            Self::Gravel => 0.012,
            Self::Stone => 0.016,
            Self::Timber => 0.025,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Surface {
    pub kind: Kind,
    pub points: Vec<Point>,
    pub width: f32,
    pub closed: bool,
    pub smooth: bool,
}

impl Surface {
    pub(crate) fn is_loop(&self) -> bool {
        self.closed || self.kind == Kind::Water
    }
}

pub fn validate(surfaces: &[Surface], site: Site) -> Result<(), String> {
    if surfaces.len() > 256 {
        return Err("A site can have up to 256 paths and ponds.".into());
    }
    for s in surfaces {
        let minimum = if s.is_loop() { 3 } else { 2 };
        if !(minimum..=128).contains(&s.points.len()) {
            return Err(format!("Use {minimum} to 128 points for this shape."));
        }
        if !s.width.is_finite() || (s.kind != Kind::Water && !(0.5..=12.).contains(&s.width)) {
            return Err("Use a path width between 0.5 and 12 metres.".into());
        }
        if !s.points.iter().all(|&p| site.contains(p)) {
            return Err("Keep path and pond points inside the site.".into());
        }
        if s.points.windows(2).any(|p| p[0] == p[1])
            || s.is_loop() && s.points.first() == s.points.last()
        {
            return Err("Move adjacent points apart.".into());
        }
        if s.kind == Kind::Water && !planting::simple(&s.points) {
            return Err("Draw a pond of at least 0.25 m² without crossing its banks.".into());
        }
    }
    Ok(())
}

/// Interpolating cubic with a shared tangent at each control. Limit the
/// tangent to the shorter adjacent edge so a long leg can't kink a short one.
/// A closed outline omits the duplicate last point, like planting polygons.
pub fn outline(s: &Surface) -> Vec<Point> {
    let n = s.points.len();
    if !s.smooth || n < 2 {
        return s.points.clone();
    }
    let closed = s.is_loop();
    let at = |i: usize| Vec2::from(s.points[i % n]);
    let tangent = |i: usize| {
        if !closed && i == 0 {
            return at(1) - at(0);
        }
        if !closed && i == n - 1 {
            return at(i) - at(i - 1);
        }
        let a = at(i) - at(i + n - 1);
        let b = at(i + 1) - at(i);
        ((a + b) * 0.5).clamp_length_max(a.length().min(b.length()))
    };
    let mut result = Vec::with_capacity(n * 8);
    for i in 0..if closed { n } else { n - 1 } {
        let (p, q, u, v) = (at(i), at(i + 1), tangent(i), tangent(i + 1));
        result.push(p.to_array());
        for j in 1..8 {
            let t = j as f32 * 0.125;
            let a = 1. - t;
            result.push((p.lerp(q, t * t * (3. - 2. * t)) + a * t * (u * a - v * t)).into());
        }
    }
    if !closed {
        result.push(s.points[n - 1]);
    }
    result
}

#[derive(Clone, Copy)]
struct Segment {
    start: Vec2,
    end: Vec2,
    delta: Vec2,
    inv_len_sq: f32,
}
impl Segment {
    fn new(start: Vec2, end: Vec2) -> Self {
        let delta = end - start;
        Self {
            start,
            end,
            delta,
            inv_len_sq: delta.length_squared().max(1e-12).recip(),
        }
    }
    fn nearest(self, p: Vec2) -> Vec2 {
        self.start + self.delta * ((p - self.start).dot(self.delta) * self.inv_len_sq).clamp(0., 1.)
    }
    fn x_at(self, z: f32) -> f32 {
        self.start.x + self.delta.x * ((z - self.start.y) / self.delta.y)
    }
}

struct Shape {
    kind: Kind,
    half: f32,
    closed: bool,
    points: Vec<Vec2>,
    min: Vec2,
    max: Vec2,
    // Bucket edges by z so a 20 ha planting plan need only test segments
    // near the current row. A bank crossing uses these same edges.
    rows: Vec<Vec<Segment>>,
    scale: f32,
}

impl Shape {
    fn new(s: &Surface) -> Self {
        let points: Vec<Vec2> = outline(s).into_iter().map(Vec2::from).collect();
        let min = points.iter().copied().fold(Vec2::MAX, Vec2::min);
        let max = points.iter().copied().fold(Vec2::MIN, Vec2::max);
        let half = if s.kind == Kind::Water {
            0.
        } else {
            s.width * 0.5
        };
        let margin = half + 0.5;
        // A horizontal path fits in just one bin. Splitting more finely
        // than the planting margin would only duplicate segment tests.
        let count = (((max.y - min.y) / margin).ceil() as usize).clamp(1, points.len().min(128));
        let mut shape = Self {
            kind: s.kind,
            half,
            closed: s.is_loop(),
            points,
            min,
            max,
            rows: vec![Vec::new(); count],
            scale: count as f32 / (max.y - min.y).max(0.01),
        };
        for i in 0..shape.segments() {
            let (a, b) = shape.ends(i);
            let start = shape.row(a.y.min(b.y) - margin);
            let end = shape.row(a.y.max(b.y) + margin);
            let segment = Segment::new(a, b);
            for row in &mut shape.rows[start..=end] {
                row.push(segment);
            }
        }
        shape
    }
    fn segments(&self) -> usize {
        self.points.len() - usize::from(!self.closed)
    }
    fn ends(&self, i: usize) -> (Vec2, Vec2) {
        (self.points[i], self.points[(i + 1) % self.points.len()])
    }
    fn row(&self, z: f32) -> usize {
        (((z - self.min.y) * self.scale) as usize).min(self.rows.len() - 1)
    }
    fn covers(&self, p: Vec2, clearance: f32) -> bool {
        let r = self.half + clearance;
        if p.x < self.min.x - r
            || p.x > self.max.x + r
            || p.y < self.min.y - r
            || p.y > self.max.y + r
        {
            return false;
        }
        let mut inside = false;
        for &edge in &self.rows[self.row(p.y)] {
            if edge.nearest(p).distance_squared(p) <= r * r {
                return true;
            }
            if self.kind == Kind::Water
                && (edge.start.y > p.y) != (edge.end.y > p.y)
                && p.x < edge.x_at(p.y)
            {
                inside = !inside;
            }
        }
        inside
    }
}

pub struct Layout(Vec<Shape>);

impl Layout {
    pub fn new(surfaces: &[Surface]) -> Self {
        Self(
            surfaces
                .iter()
                .filter(|s| s.points.len() >= 2)
                .map(Shape::new)
                .collect(),
        )
    }

    pub fn excludes(&self, x: f32, z: f32) -> bool {
        self.blocked(x, z, 0.16)
    }

    pub(super) fn blocked(&self, x: f32, z: f32, clearance: f32) -> bool {
        self.0.iter().any(|s| s.covers(vec2(x, z), clearance))
    }

    pub(crate) fn material(&self, x: f32, z: f32) -> Option<Kind> {
        self.0
            .iter()
            .filter(|s| s.covers(vec2(x, z), 0.))
            .map(|s| s.kind)
            .max_by(|a, b| a.height().total_cmp(&b.height()))
    }

    /// Nearest centerline point, heading from +Z, half width and floor level.
    pub fn nearest_path(&self, x: f32, z: f32) -> Option<(Point, f32, f32, f32)> {
        let p = vec2(x, z);
        let mut best = f32::INFINITY;
        let mut result = None;
        for s in self.0.iter().filter(|s| s.kind != Kind::Water) {
            for i in 0..s.segments() {
                let (a, b) = s.ends(i);
                let nearest = Segment::new(a, b).nearest(p);
                let dist = nearest.distance_squared(p);
                if dist < best {
                    best = dist;
                    result = Some((
                        nearest.into(),
                        (b.x - a.x).atan2(b.y - a.y),
                        s.half,
                        s.kind.height(),
                    ));
                }
            }
        }
        result
    }

    /// Return the contiguous range of opaque ground quads in paint order.
    pub(super) fn draw(&self, m: &mut Mesh, site: Site, gravel: [u8; 3]) -> std::ops::Range<usize> {
        self.draw_surfaces(
            m,
            vec2(site.x(), site.z()),
            gravel,
            cfg!(target_os = "macos"),
        )
    }

    fn draw_surfaces(
        &self,
        m: &mut Mesh,
        bounds: Vec2,
        gravel: [u8; 3],
        order_water: bool,
    ) -> std::ops::Range<usize> {
        let mut start = m.vertices.len();
        let ponds = self.0.iter().filter(|s| s.kind == Kind::Water);
        for pond in ponds.clone() {
            pond.water(m, bounds);
            if !order_water {
                pond.bank(m, bounds);
            }
        }
        if order_water {
            // Apple software GL can lose the 6 mm depth gap to the floor
            // across a long scan. Paint water over soil, then every bank
            // above every fill, even where two ponds overlap.
            for pond in ponds {
                pond.bank(m, bounds);
            }
        } else {
            start = m.vertices.len();
        }
        // Match material() and the editor's topmost pick. Within a level,
        // lay every kerb before any paving so a branch opens a gap in both
        // kerbs at a junction. Later tiles win ties in saved design order.
        for kind in [Kind::Gravel, Kind::Stone, Kind::Timber] {
            for part in [Part::Edge, Part::Paving, Part::Inlay] {
                for shape in self.0.iter().filter(|s| s.kind == kind) {
                    shape.path(m, bounds, gravel, part);
                }
            }
        }
        start..m.vertices.len()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Edge,
    Paving,
    Inlay,
}

fn lifted(at: Vec2, y: f32, bounds: Vec2) -> glam::Vec3 {
    let v = at.clamp(-bounds, bounds);
    vec3(v.x, y, v.y)
}

// In the ground pass a saturated red lane (1.25 after unpacking, above
// the maximum lit terrain value) tags water. Green varies continuously
// from open water to the shoreline. Keep the 16-byte vertex layout.
fn water_quad(m: &mut Mesh, corners: [glam::Vec3; 4], shore: bool) {
    m.vertices.extend([0, 1, 2, 2, 3, 0].map(|i| {
        let p = corners[i];
        let bank = if shore && i < 2 { 1023 } else { 0 };
        [p.x, p.y, p.z, f32::from_bits(1023 | (bank << 10))]
    }));
}

// Apple software GL can drop a long, thin triangle when its far end is
// behind the eye. Break up horizontal pond spans at build time. Keep
// the original bank vertices and cap subdivisions per bank interval.
fn split_water_span(m: &mut Mesh, [a, b, c, d]: [glam::Vec3; 4], levels: [&[Vec2]; 2]) {
    // At a concave corner one span meets two. Split at those corners
    // first so both bands use exactly the same samples on the shared edge.
    let edge = |from: glam::Vec3, to: glam::Vec3, row: &[Vec2]| {
        const MAX_STEPS: usize = 18;
        let mut points = Vec::with_capacity(MAX_STEPS + 1);
        points.push(from);
        let cuts = row.iter().map(|p| p.x).filter(|&x| from.x < x && x < to.x);
        let mut left = from;
        for x in cuts.chain([to.x]) {
            let width = x - left.x;
            let steps = (width.abs() / 2.).ceil().clamp(1., MAX_STEPS as f32) as usize;
            for i in 1..steps {
                points.push(left.with_x(left.x + width * (i as f32 / steps as f32)));
            }
            left.x = x;
            points.push(left);
        }
        points
    };
    let lo = edge(a, b, levels[0]);
    let hi = edge(d, c, levels[1]);
    // Repeat vertices on the shorter edge to close gaps with triangles.
    let count = lo.len().max(hi.len()) - 1;
    let at = |edge: &[glam::Vec3], i: usize| edge[(i * (edge.len() - 1) + count / 2) / count];
    for i in 0..count {
        water_quad(
            m,
            [at(&lo, i), at(&lo, i + 1), at(&hi, i + 1), at(&hi, i)],
            false,
        );
    }
}

impl Shape {
    // Miter the two sides together at joins, bounding sharp turns to keep
    // corners from sending long spikes across neighboring beds.
    fn rail(&self, i: usize) -> Vec2 {
        let n = self.points.len();
        let tangent = |j| {
            let (a, b) = self.ends(j);
            (b - a).normalize_or_zero().perp()
        };
        if !self.closed {
            if i == 0 {
                return tangent(0);
            }
            if i == n - 1 {
                return tangent(i - 1);
            }
        }
        let prev = tangent((i + n - 1) % n);
        let next = tangent(i);
        let bisector = (prev + next).normalize_or_zero();
        bisector / bisector.dot(next).max(0.55)
    }

    fn path(&self, m: &mut Mesh, bounds: Vec2, gravel: [u8; 3], part: Part) {
        if part == Part::Inlay && (self.kind != Kind::Stone || self.half <= 1.5) {
            return;
        }
        let level = self.kind.height();
        let edge = 0.09_f32.min(self.half * 0.16);
        let inner = self.half - edge;
        let mut plank = 0;
        for i in 0..self.segments() {
            let (a, b) = self.ends(i);
            let u = self.rail(i);
            let v = self.rail((i + 1) % self.points.len());
            let point = |t: f32, w: f32, y: f32| lifted((a + u * w).lerp(b + v * w, t), y, bounds);
            let mut strip = |from: f32, to: f32, left: f32, right: f32, y: f32, color| {
                m.quad(
                    point(from, left, y),
                    point(from, right, y),
                    point(to, right, y),
                    point(to, left, y),
                    color,
                );
            };
            if part == Part::Edge {
                let border = if self.kind == Kind::Timber {
                    [153, 125, 86]
                } else {
                    [175, 150, 106]
                };
                for sign in [-1., 1.] {
                    strip(0., 1., inner * sign, self.half * sign, level, border);
                }
                continue;
            }
            if self.kind == Kind::Gravel {
                strip(0., 1., -inner, inner, level, gravel);
                continue;
            }
            let timber = self.kind == Kind::Timber;
            let unit = if timber { 0.18 } else { 0.85 };
            let count = (a.distance(b) / unit).round().clamp(1., 128.) as usize;
            for j in 0..count {
                let t = j as f32 / count as f32;
                let end = (j + 1) as f32 / count as f32;
                if part == Part::Inlay {
                    strip(t, end, -0.085, 0.085, level + 0.002, [192, 166, 124]);
                } else if timber {
                    let color = [
                        [188, 134, 85],
                        [202, 151, 98],
                        [197, 144, 89],
                        [207, 157, 107],
                        [188, 138, 88],
                    ][plank % 5];
                    // The shader filters the narrow gap between planks.
                    // Geometric slits break into dashes without MSAA.
                    strip(t, end, -inner, inner, level, color);
                } else {
                    let color = match plank % 14 {
                        0 => [203, 177, 137],
                        2 | 4 | 6 | 8 | 10 | 12 => [227, 205, 169],
                        _ => [231, 209, 173],
                    };
                    strip(t, end, -inner, inner, level, color);
                }
                plank += 1;
            }
        }
    }

    // Fill each horizontal band between adjacent vertex heights in pairs.
    // A concave pond may have several disjoint spans at the same height.
    fn water(&self, m: &mut Mesh, bounds: Vec2) {
        let level = Kind::Water.height();
        let mut points = self.points.clone();
        // The two signs of zero share a row. Sort all its cuts left to right.
        points.sort_unstable_by(|a, b| {
            if a.y == b.y {
                a.x.total_cmp(&b.x)
            } else {
                a.y.total_cmp(&b.y)
            }
        });
        let mut levels = points.chunk_by(|a, b| a.y == b.y);
        let Some(mut bottom) = levels.next() else {
            return;
        };
        let mut spans = Vec::new();
        for top in levels {
            let (lo, hi) = (bottom[0].y, top[0].y);
            spans.clear();
            for &edge in &self.rows[self.row((lo + hi) * 0.5)] {
                let a = edge.start.y;
                let b = edge.end.y;
                if a.min(b) < hi && a.max(b) > lo && edge.delta.y != 0. {
                    // On a split row even the last bit of the endpoint
                    // matters. Reconstructing it can add a spurious cut.
                    let x = |z| {
                        if cfg!(target_os = "macos") && z == b {
                            edge.end.x
                        } else {
                            edge.x_at(z)
                        }
                    };
                    spans.push((x(lo), x(hi)));
                }
            }
            spans.sort_unstable_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
            let water = |x, z| lifted(vec2(x, z), level, bounds);
            for span in spans.as_chunks::<2>().0 {
                let corners = [
                    water(span[0].0, lo),
                    water(span[1].0, lo),
                    water(span[1].1, hi),
                    water(span[0].1, hi),
                ];
                if cfg!(target_os = "macos") {
                    split_water_span(m, corners, [bottom, top]);
                } else {
                    water_quad(m, corners, false);
                }
            }
            bottom = top;
        }
    }

    fn bank(&self, m: &mut Mesh, bounds: Vec2) {
        let level = Kind::Water.height();
        let clockwise = (0..self.segments())
            .map(|i| {
                let (a, b) = self.ends(i);
                a.perp_dot(b)
            })
            .sum::<f32>()
            < 0.;
        let direction = if clockwise { -1. } else { 1. };
        let bank = ((self.max - self.min).min_element() * 0.08).min(4.5);
        for i in 0..self.segments() {
            let (a, b) = self.ends(i);
            let u = self.rail(i) * bank * direction;
            let v = self.rail((i + 1) % self.points.len()) * bank * direction;
            let y = level + 0.001;
            let lip = 0.20 * (0.60 / bank).min(1.);
            m.quad(
                lifted(a - u * lip, y, bounds),
                lifted(b - v * lip, y, bounds),
                lifted(b, y, bounds),
                lifted(a, y, bounds),
                [151, 141, 103],
            );
            water_quad(
                m,
                [
                    lifted(a, y, bounds),
                    lifted(b, y, bounds),
                    lifted(b + v, y, bounds),
                    lifted(a + u, y, bounds),
                ],
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path() -> Surface {
        Surface {
            kind: Kind::Timber,
            points: vec![[1., -9.], [1., 0.], [1., 9.]],
            width: 2.,
            closed: false,
            smooth: true,
        }
    }

    // Sample the last path triangle covering a point, as the ground pass does.
    fn paving(surfaces: &[Surface]) -> impl Fn(f32, f32) -> (f32, u32) + use<> {
        let mut mesh = Mesh::default();
        let range = Layout::new(surfaces).draw(&mut mesh, Site::default(), [215, 191, 148]);
        assert_eq!((range.start % 6, range.end % 6), (0, 0));
        move |x, z| {
            let hit = mesh.vertices[range.clone()]
                .as_chunks::<3>()
                .0
                .iter()
                .rfind(|tri| {
                    let [a, b, c] = tri.map(|v| vec2(v[0] - x, v[2] - z));
                    let sides = [a.perp_dot(b), b.perp_dot(c), c.perp_dot(a)];
                    sides.iter().all(|&d| d > 0.) || sides.iter().all(|&d| d < 0.)
                })
                .unwrap();
            (hit[0][1], hit[0][3].to_bits())
        }
    }

    #[test]
    fn junctions_hide_both_inner_kerbs_and_retain_the_outside_edges() {
        for kind in [Kind::Gravel, Kind::Stone, Kind::Timber] {
            let across = Surface {
                kind,
                points: vec![[-5., 0.], [5., 0.]],
                smooth: false,
                ..path()
            };
            let along = Surface {
                points: vec![[0., -5.], [0., 5.]],
                ..across.clone()
            };
            let x = paving(std::slice::from_ref(&across));
            let z = paving(std::slice::from_ref(&along));
            let mut pair = [across, along];
            for _ in 0..2 {
                let both = paving(&pair);
                assert_ne!(x(0.27, 0.96), z(0.27, 0.96));
                assert_eq!(both(0.27, 0.96), z(0.27, 0.96));
                assert_eq!(both(0.96, 0.27), x(0.96, 0.27));
                assert_eq!(both(2.27, 0.96), x(2.27, 0.96));
                assert_eq!(both(0.96, 2.27), z(0.96, 2.27));
                pair.reverse();
            }
        }
    }

    #[test]
    fn a_path_can_cross_itself_and_bridges_stay_above_the_paving() {
        let crossing = Surface {
            kind: Kind::Gravel,
            points: vec![[-5., 0.], [5., 0.], [5., -5.], [0., -5.], [0., 5.]],
            smooth: false,
            ..path()
        };
        let surface = paving(std::slice::from_ref(&crossing));
        assert_eq!(surface(0.96, 0.27), surface(0.27, 0.96));
        assert_ne!(surface(0.96, 0.27), surface(0.96, 2.27));
        let stone = Surface {
            kind: Kind::Stone,
            points: vec![[-5., 0.], [5., 0.]],
            width: 4.,
            smooth: false,
            ..path()
        };
        let mut layers = [path(), stone, crossing];
        for _ in 0..2 {
            let top = paving(&layers);
            assert_eq!(top(0.27, 0.031).0, Kind::Timber.height());
            assert_eq!(top(-1.27, 0.031).0, Kind::Stone.height() + 0.002);
            assert_eq!(top(-1.27, 0.27).0, Kind::Stone.height());
            layers.reverse();
        }
    }

    #[test]
    fn path_geometry_drives_visitor_heading_and_planting_clearance() {
        let mut s = path();
        assert_eq!(
            outline(&s).iter().step_by(8).copied().collect::<Vec<_>>(),
            s.points
        );
        let layout = Layout::new(std::slice::from_ref(&s));
        assert_eq!(layout.nearest_path(3., 1.), Some(([1., 1.], 0., 1., 0.025)));
        assert!(layout.excludes(2.15, 8.9));
        assert!(!layout.excludes(2.17, 8.9));
        s.width = 4.;
        s.kind = Kind::Stone;
        let edited = Layout::new(&[s]);
        assert!(edited.excludes(2.17, 8.9));
        assert_eq!(edited.material(2.17, 8.9), Some(Kind::Stone));
    }

    #[test]
    fn split_water_keeps_banks_and_shared_edges_exact() {
        let level = Kind::Water.height();
        for (width, count) in [(2., 1), (23., 12), (1000., 18)] {
            let a = vec3(-width * 0.5, level, 0.25);
            let b = vec3(width * 0.5, level, 0.25);
            let c = vec3(1., level, 0.69);
            let d = vec3(-0.2, level, 0.69);
            let mut m = Mesh::default();
            split_water_span(&mut m, [a, b, c, d], [&[], &[]]);
            assert_eq!(m.vertices.len(), count * 6);
            let vertex = |p: glam::Vec3| [p.x, p.y, p.z, f32::from_bits(1023)];
            let mut left = (vertex(a), vertex(d));
            for &[lo, next_lo, next_hi, _, hi, _] in m.vertices.as_chunks::<6>().0 {
                assert_eq!((lo, hi), left);
                assert!(next_lo[0] > lo[0] && next_hi[0] >= hi[0]);
                assert_eq!(next_lo[1..], vertex(b)[1..]);
                assert_eq!(next_hi[1..], vertex(c)[1..]);
                left = (next_lo, next_hi);
            }
            assert_eq!(left, (vertex(b), vertex(c)));
        }
    }

    #[test]
    fn a_water_band_and_two_neighbours_share_the_same_edge() {
        let p = |x, z| vec3(x, Kind::Water.height(), z);
        let join = [vec2(1.1, 0.)];
        let (a, b, c) = (p(-8., 0.), p(1.1, 0.), p(4.4, 0.));
        let mut lower = Mesh::default();
        let mut upper = Mesh::default();
        split_water_span(&mut lower, [p(-15., -1.), p(8., -1.), c, a], [&[], &join]);
        split_water_span(&mut upper, [a, b, p(1., 1.), p(-6., 1.)], [&join, &[]]);
        split_water_span(&mut upper, [b, c, p(9., 1.), p(2., 1.)], [&join, &[]]);
        let edge = |m: &Mesh| {
            let mut xs: Vec<_> = m
                .vertices
                .iter()
                .filter(|v| v[2] == 0.)
                .map(|v| v[0])
                .collect();
            xs.sort_unstable_by(f32::total_cmp);
            xs.dedup();
            xs
        };
        let xs = edge(&lower);
        assert!(xs.contains(&b.x));
        assert_eq!(xs.len(), 8);
        assert_eq!(xs, edge(&upper));
    }

    #[test]
    fn ordered_ponds_keep_both_banks_above_the_water_and_below_the_bridge() {
        let pond = |x: f32| Surface {
            kind: Kind::Water,
            points: planting::rectangle([x - 3., -4.], [x + 3., 4.]),
            width: 1.,
            closed: true,
            smooth: false,
        };
        let layout = Layout::new(&[pond(-1.), path(), pond(1.)]);
        let render = |ordered| {
            let mut mesh = Mesh::default();
            mesh.vertices.resize(6, [0.; 4]);
            let range = layout.draw_surfaces(&mut mesh, Vec2::splat(10.), [0; 3], ordered);
            (mesh.vertices, range)
        };
        let (normal, paths) = render(false);
        let (ordered, all) = render(true);
        assert_eq!(all, 6..normal.len());
        assert_eq!(paths.end, all.end);
        assert_eq!(normal[paths.clone()], ordered[paths.clone()]);
        assert!(
            ordered[paths.clone()]
                .iter()
                .all(|v| v[1] == Kind::Timber.height())
        );
        let water = &ordered[all.start..paths.start];
        let banks = 2 * 4 * 2 * 6;
        assert!(water.len() > banks);
        let (fill, shore) = water.split_at(water.len() - banks);
        assert!(fill.iter().all(|v| v[1] == Kind::Water.height()));
        assert!(shore.iter().all(|v| v[1] == Kind::Water.height() + 0.001));
    }

    #[test]
    fn water_gradients_run_inward_and_stay_under_the_boardwalk() {
        let mut pond = Surface {
            kind: Kind::Water,
            points: planting::rectangle([-4., -4.], [4., 4.]),
            width: 1.,
            closed: true,
            smooth: false,
        };
        for _ in 0..2 {
            pond.points.reverse();
            let layout = Layout::new(&[pond.clone(), path()]);
            assert_eq!(layout.material(1., 0.), Some(Kind::Timber));
            let mut mesh = Mesh::default();
            layout.draw(&mut mesh, Site::default(), [0; 3]);
            let mut deep = 0;
            let mut shore = 0;
            for [x, y, z, packed] in mesh.vertices {
                let bits = packed.to_bits();
                if bits & 1023 != 1023 {
                    continue;
                }
                assert!(packed.is_finite() && y < Kind::Gravel.height());
                assert_eq!(bits >> 20, 0);
                let edge = x.abs().max(z.abs());
                if bits >> 10 == 1023 {
                    assert_eq!(edge, 4.);
                    shore += 1;
                } else if y > Kind::Water.height() {
                    assert!(edge < 4.);
                    deep += 1;
                }
            }
            assert_eq!((deep, shore), (12, 12));
        }
    }

    #[test]
    fn concave_pond_fills_only_water_for_either_winding() {
        let mut s = Surface {
            kind: Kind::Water,
            points: vec![
                [-4., -4.],
                [4., -4.],
                [4., 4.],
                [1., 4.],
                [1., -0.],
                [-1., 0.],
                [-1., 4.],
                [-4., 4.],
            ],
            width: 2.,
            closed: false,
            smooth: false,
        };
        for _ in 0..2 {
            s.points.reverse();
            validate(std::slice::from_ref(&s), Site::default()).unwrap();
            let layout = Layout::new(std::slice::from_ref(&s));
            assert!(layout.excludes(0., -2.));
            assert!(layout.excludes(-3., 2.));
            assert!(layout.excludes(3., 2.));
            assert!(!layout.excludes(0., 2.));
            assert!(layout.nearest_path(0., 0.).is_none());
            let mut mesh = Mesh::default();
            layout.draw(&mut mesh, Site::default(), [0; 3]);
            let area: f32 = mesh
                .vertices
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| t[0][1] == Kind::Water.height())
                .map(|t| {
                    let p = |i: usize| vec2(t[i][0], t[i][2]);
                    (p(0) - p(1)).perp_dot(p(0) - p(2)).abs() * 0.5
                })
                .sum();
            assert_eq!(area, planting::area(&s.points));
        }
    }

    #[test]
    fn rejects_invalid_control_points_and_widths() {
        let invalid = |s| validate(&[s], Site::default()).is_err();
        assert!(invalid(Surface {
            width: f32::NAN,
            ..path()
        }));
        assert!(invalid(Surface {
            width: 12.1,
            ..path()
        }));
        assert!(invalid(Surface {
            points: vec![[0.; 2]; 2],
            ..path()
        }));
        assert!(invalid(Surface {
            points: vec![[0.; 2], [0., f32::INFINITY]],
            ..path()
        }));
        assert!(invalid(Surface {
            points: vec![[0.; 2], [0., 1.]],
            closed: true,
            ..path()
        }));
        assert!(invalid(Surface {
            kind: Kind::Water,
            ..path()
        }));
    }
}
