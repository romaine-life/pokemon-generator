//! The sprite grid. Creatures face the viewer and are drawn mirror-symmetric about the
//! vertical center line, except for a tail, which curls out on one side.

use super::rng::clamp;

pub(crate) const GRID_W: usize = 40;
pub(crate) const GRID_H: usize = 40;
pub(crate) const MID_X: f64 = GRID_W as f64 / 2.0;

/// Materials a cell can be painted with. Each gets its own color, and the colorizer shades
/// geometry materials and leaves the face flat.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) enum Material {
    #[default]
    Empty,
    Body,
    Belly,
    Accent,
    Pattern,
    Wing,
    EyeWhite,
    Pupil,
    Shine,
    Mouth,
    Cheek,
    Tip,
    Aura,
    Shadow,
}

pub(crate) const MATERIALS: usize = 14;

impl Material {
    /// Flat materials aren't shaded and don't form part edges.
    pub fn flat(self) -> bool {
        matches!(
            self,
            Material::EyeWhite
                | Material::Pupil
                | Material::Shine
                | Material::Mouth
                | Material::Cheek
        )
    }

    /// Glow materials sit behind the creature without an outline.
    pub fn glow(self) -> bool {
        matches!(self, Material::Aura | Material::Shadow)
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Cell {
    pub mat: Material,
    /// Which drawn part the cell belongs to; later parts are in front.
    pub z: i32,
}

#[derive(Clone, Copy)]
pub(crate) struct Pt {
    pub x: f64,
    pub y: f64,
}

pub(crate) fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

pub(crate) struct Canvas {
    pub c: [[Cell; GRID_W]; GRID_H],
    z: i32,
    /// Something was drawn outside the safe area, so the creature must shrink.
    pub clipped: bool,
}

impl Canvas {
    pub fn new() -> Canvas {
        Canvas {
            c: [[Cell::default(); GRID_W]; GRID_H],
            z: 0,
            clipped: false,
        }
    }

    /// Starts a new geometric part, in front of everything drawn so far.
    pub fn part(&mut self) -> i32 {
        self.z += 1;
        self.z
    }

    /// Paints a cell inside the safe area, which leaves a free column or row on every side
    /// for the outline and a margin between it and the edge.
    pub fn set(&mut self, x: i64, y: i64, m: Material) {
        if x < 2 || y < 2 || x > GRID_W as i64 - 3 || y > GRID_H as i64 - 2 {
            if !m.glow() {
                self.clipped = true;
            }
            return;
        }
        self.c[y as usize][x as usize] = Cell { mat: m, z: self.z };
    }

    pub fn at(&self, x: i64, y: i64) -> Cell {
        if x < 0 || y < 0 || x >= GRID_W as i64 || y >= GRID_H as i64 {
            return Cell::default();
        }
        self.c[y as usize][x as usize]
    }

    /// Sets every cell whose center is inside the shape.
    pub fn fill(
        &mut self,
        inside: impl Fn(f64, f64) -> bool,
        min_x: f64,
        min_y: f64,
        max_x: f64,
        max_y: f64,
        m: Material,
    ) {
        let mut y = min_y.floor() as i64 - 1;
        while y <= max_y.ceil() as i64 + 1 {
            let mut x = min_x.floor() as i64 - 1;
            while x <= max_x.ceil() as i64 + 1 {
                if inside(x as f64 + 0.5, y as f64 + 0.5) {
                    self.set(x, y, m);
                }
                x += 1;
            }
            y += 1;
        }
    }

    pub fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, m: Material) {
        let (rx, ry) = (rx.max(0.6), ry.max(0.6));
        self.fill(
            |px, py| {
                let (dx, dy) = ((px - cx) / rx, (py - cy) / ry);
                dx * dx + dy * dy <= 1.0
            },
            cx - rx,
            cy - ry,
            cx + rx,
            cy + ry,
            m,
        );
    }

    /// Draws an ellipse dx right of center and its mirror image.
    pub fn ellipse_sym(&mut self, dx: f64, cy: f64, rx: f64, ry: f64, m: Material) {
        self.ellipse(MID_X + dx, cy, rx, ry, m);
        if dx.abs() > 0.01 {
            self.ellipse(MID_X - dx, cy, rx, ry, m);
        }
    }

    /// A line segment with round ends and radius r.
    #[allow(clippy::too_many_arguments)]
    pub fn capsule(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, r: f64, m: Material) {
        let r = r.max(0.55);
        let (vx, vy) = (x2 - x1, y2 - y1);
        let l2 = vx * vx + vy * vy;
        self.fill(
            |px, py| {
                let mut t = 0.0;
                if l2 > 0.0 {
                    t = clamp(((px - x1) * vx + (py - y1) * vy) / l2, 0.0, 1.0);
                }
                let (ex, ey) = (px - (x1 + t * vx), py - (y1 + t * vy));
                ex * ex + ey * ey <= r * r
            },
            x1.min(x2) - r,
            y1.min(y2) - r,
            x1.max(x2) + r,
            y1.max(y2) + r,
            m,
        );
    }

    pub fn capsule_sym(&mut self, dx1: f64, y1: f64, dx2: f64, y2: f64, r: f64, m: Material) {
        self.capsule(MID_X + dx1, y1, MID_X + dx2, y2, r, m);
        self.capsule(MID_X - dx1, y1, MID_X - dx2, y2, r, m);
    }

    pub fn tri(&mut self, a: Pt, b: Pt, c: Pt, m: Material) {
        let sign = |p: Pt, q: Pt, r: Pt| (p.x - r.x) * (q.y - r.y) - (q.x - r.x) * (p.y - r.y);
        self.fill(
            |px, py| {
                let p = pt(px, py);
                let (d1, d2, d3) = (sign(p, a, b), sign(p, b, c), sign(p, c, a));
                let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                !(neg && pos)
            },
            a.x.min(b.x.min(c.x)),
            a.y.min(b.y.min(c.y)),
            a.x.max(b.x.max(c.x)),
            a.y.max(b.y.max(c.y)),
            m,
        );
    }

    /// Draws a triangle given in offsets from center, and its mirror image.
    pub fn tri_sym(&mut self, a: Pt, b: Pt, c: Pt, m: Material) {
        self.tri(
            pt(MID_X + a.x, a.y),
            pt(MID_X + b.x, b.y),
            pt(MID_X + c.x, c.y),
            m,
        );
        self.tri(
            pt(MID_X - a.x, a.y),
            pt(MID_X - b.x, b.y),
            pt(MID_X - c.x, c.y),
            m,
        );
    }

    /// Recolors cells already drawn with one of the given materials, where inside holds,
    /// without changing which part they belong to. inside also sees the cell.
    pub fn paint(
        &mut self,
        inside: impl Fn(f64, f64, Cell) -> bool,
        m: Material,
        over: &[Material],
    ) {
        for (y, row) in self.c.iter_mut().enumerate() {
            for (x, c) in row.iter_mut().enumerate() {
                if c.mat == Material::Empty || !inside(x as f64 + 0.5, y as f64 + 0.5, *c) {
                    continue;
                }
                if over.contains(&c.mat) {
                    c.mat = m;
                }
            }
        }
    }

    /// Paints one cell and its mirror image, where the creature already is (a face never
    /// spills off its head).
    pub fn dot(&mut self, x: i64, y: i64, m: Material) {
        for xx in [x, GRID_W as i64 - 1 - x] {
            if xx < 1 || y < 1 || xx > GRID_W as i64 - 2 || y > GRID_H as i64 - 2 {
                continue;
            }
            let c = &mut self.c[y as usize][xx as usize];
            if c.mat != Material::Empty && !c.mat.glow() {
                c.mat = m;
            }
        }
    }
}
