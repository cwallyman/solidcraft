//! The view cube: a cube with its six sides named, drawn as the camera poses it. A click on a side
//! returns it and a click on the Home chip returns Home; the app turns the camera. A drag on it
//! is [`crate::view_compass::orbit`]'s.
use crate::BackingTooltipExt as _;
use crate::view_compass::ViewAxes;
use egui::{Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2, vec2};
use solidcraft_theme::Tokens;

/// Half a side of the cube, in points: its corners stay inside a [`SIZE`] box as it turns.
const HALF: f32 = 30.0;
/// The box the cube turns in, with the Home chip in its corner.
pub const SIZE: f32 = 112.0;
/// The share of a side its name may fill.
const NAME_SHARE: f32 = 0.82;
/// How far a side must face the viewer to be drawn and picked.
const FACING: f64 = 0.02;

/// One side of the cube: its standard view, and its outward, rightward and upward directions (Z up)
/// as read from outside.
struct Side {
    view: &'static str,
    out: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
}

const SIDES: [Side; 6] = [
    Side { view: "front", out: [0.0, -1.0, 0.0], right: [1.0, 0.0, 0.0], up: [0.0, 0.0, 1.0] },
    Side { view: "back", out: [0.0, 1.0, 0.0], right: [-1.0, 0.0, 0.0], up: [0.0, 0.0, 1.0] },
    Side { view: "right", out: [1.0, 0.0, 0.0], right: [0.0, 1.0, 0.0], up: [0.0, 0.0, 1.0] },
    Side { view: "left", out: [-1.0, 0.0, 0.0], right: [0.0, -1.0, 0.0], up: [0.0, 0.0, 1.0] },
    Side { view: "top", out: [0.0, 0.0, 1.0], right: [1.0, 0.0, 0.0], up: [0.0, 1.0, 0.0] },
    Side { view: "bottom", out: [0.0, 0.0, -1.0], right: [1.0, 0.0, 0.0], up: [0.0, -1.0, 0.0] },
];

/// What the user chose on the cube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CubeAction {
    /// A side was clicked: its standard view (`"front"`, ... `"bottom"`).
    View(&'static str),
    Home,
}

/// One frame of the cube.
pub struct Cube<'a> {
    /// The area it may paint in.
    pub clip: Rect,
    /// The box it is drawn in.
    pub rect: Rect,
    /// The camera's axes in a Z-up frame.
    pub axes: ViewAxes,
    /// The pointer, when it may act on the cube.
    pub pointer: Option<Pos2>,
    /// A drag on it is turning the view (no side lights while it does).
    pub orbiting: bool,
    /// The name shown on a side, by its view.
    pub name: &'a dyn Fn(&'static str) -> String,
    pub home_label: &'a str,
}

/// A side as drawn: its middle, and where a step of one to its right and up goes.
struct Posed {
    centre: Pos2,
    right: Vec2,
    up: Vec2,
}

fn pose(axes: &ViewAxes, centre: Pos2, side: &Side) -> Option<Posed> {
    let screen = |d| {
        let ([x, y], depth) = axes.pose(d);
        (vec2(x as f32, y as f32) * HALF, depth)
    };
    let (out, depth) = screen(side.out);
    let (right, up) = (screen(side.right).0, screen(side.up).0);
    let finite = [out, right, up].iter().all(|v| v.is_finite());
    (finite && depth > FACING).then_some(Posed { centre: centre + out, right, up })
}

impl Posed {
    fn corners(&self) -> Vec<Pos2> {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| self.centre + self.right * x + self.up * y).to_vec()
    }

    fn contains(&self, p: Pos2) -> bool {
        let det = self.right.x * self.up.y - self.right.y * self.up.x;
        if det.abs() < 1e-3 {
            return false;
        }
        let d = p - self.centre;
        let x = (d.x * self.up.y - d.y * self.up.x) / det;
        let y = (self.right.x * d.y - self.right.y * d.x) / det;
        x.abs() <= 1.0 && y.abs() <= 1.0
    }
}

/// `text` lying on the side.
fn paint_name(ui: &egui::Ui, painter: &egui::Painter, posed: &Posed, text: String, font: f32, colour: Color32) {
    let galley = painter.layout_no_wrap(text, egui::FontId::proportional(font), colour);
    let size = galley.size();
    if !(size.x > 0.0 && size.y > 0.0) {
        return;
    }
    // A long name shrinks to fit. One unit of the galley is `unit` of the side's half length.
    let unit = (1.0 / HALF).min(2.0 * NAME_SHARE / size.x);
    let [w, h] = ui.ctx().fonts(|f| f.font_image_size());
    if w == 0 || h == 0 {
        return;
    }
    let mut mesh = egui::Mesh::default();
    for row in &galley.rows {
        let Ok(base) = u32::try_from(mesh.vertices.len()) else { return };
        let glyphs = &row.row.visuals.mesh;
        mesh.indices.extend(glyphs.indices.iter().map(|i| i + base));
        mesh.vertices.extend(glyphs.vertices.iter().map(|v| {
            let at = (row.pos + v.pos.to_vec2()) - Pos2::ZERO - size * 0.5;
            let mut v = *v;
            v.pos = posed.centre + posed.right * (at.x * unit) - posed.up * (at.y * unit);
            v.uv = egui::pos2(v.uv.x / w as f32, v.uv.y / h as f32);
            v
        }));
    }
    painter.add(Shape::mesh(mesh));
}

/// Draw the cube; a side or Home clicked this frame.
pub fn show(ui: &mut egui::Ui, cube: &Cube<'_>) -> Option<CubeAction> {
    let t = Tokens::get();
    let painter = ui.painter_at(cube.clip);
    let chip = t.space_16 + t.space_2;
    let home = Rect::from_min_size(cube.rect.min + vec2(t.space_2, t.space_2), vec2(chip, chip));
    let sides: Vec<(&Side, Posed)> = SIDES.iter().filter_map(|s| pose(&cube.axes, cube.rect.center(), s).map(|p| (s, p))).collect();
    let pointer = cube.pointer.filter(|p| !cube.orbiting && !home.contains(*p));
    let over = pointer.and_then(|p| sides.iter().position(|(_, posed)| posed.contains(p)));
    for (i, (side, posed)) in sides.iter().enumerate() {
        let lit = over == Some(i);
        painter.add(Shape::convex_polygon(posed.corners(), t.panel, Stroke::new(1.0, t.border)));
        if lit {
            painter.add(Shape::convex_polygon(posed.corners(), t.accent_soft, Stroke::new(1.5, t.accent)));
        }
        paint_name(ui, &painter, posed, (cube.name)(side.view), t.font_body, t.text);
        solidcraft_ui_registry::publish_handle(&format!("view_cube:{}", side.view), posed.centre);
    }
    let mut action = None;
    if let Some((side, _)) = over.and_then(|i| sides.get(i)) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if ui.input(|i| i.pointer.primary_clicked()) {
            action = Some(CubeAction::View(side.view));
        }
    }
    let hr = ui.interact(home, ui.scope_id().with("view_cube_home"), Sense::click());
    solidcraft_ui_registry::publish_target("axis_view:home", home);
    painter.circle(home.center(), 12.0, t.overlay.gamma_multiply(if hr.hovered() { 0.9 } else { 0.5 }), Stroke::new(1.0, t.border));
    crate::icons::paint_icon(&painter, home, "home", f32::from(t.icon.a()) / 255.0);
    if hr.backing_on_hover_text(cube.home_label).clicked() {
        action = Some(CubeAction::Home);
    }
    action
}
