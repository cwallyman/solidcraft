//! The size boxes of the shape just drawn (iPad): a Pencil's lift commits the shape, and its value
//! boxes (`sketch_dims`) stay beside it. A tap on one opens the number pad; OK takes the shape
//! back and draws it again at the typed size, which becomes a dimension as a size typed while
//! drawing does. The boxes go when the design changes, the next shape starts or another tool does.

use crate::SolveApp;
use crate::tools::Tool;
use crate::viewport::Proj;
use serde_json::json;
use solidcore_record::Vec2;
use solidcraft_engine::doc::Document;
use std::sync::Arc;

/// The last shape drawn.
pub(crate) struct Drawn {
    /// The tool as it was before the shape's last point, resting on that point.
    tool: Tool,
    sketch: Option<u64>,
    /// The design before the shape and with it.
    before: Arc<Document>,
    after: Arc<Document>,
}

/// A tool about to place a point.
pub(crate) struct Mark {
    tool: Tool,
    before: Arc<Document>,
}

/// Note `tool` before it places a point, which may be its shape's last.
pub(crate) fn mark(app: &SolveApp, tool: &Tool) -> Option<Mark> {
    let keeps = cfg!(target_os = "ios")
        && !app.embedded
        && !tool.pts.is_empty()
        && solidcraft_engine::cmd::construction_line_mode(tool.cmd).is_none()
        && !crate::sketch_line_arc::in_arc_mode(tool)
        && !crate::sketch3d::drawing(app);
    keeps.then(|| Mark { tool: tool.clone(), before: app.session.doc.clone() })
}

/// The point `p` is placed and `points` are left in the tool: when it made the shape, keep its boxes.
pub(crate) fn placed(app: &mut SolveApp, mark: Option<Mark>, p: &(Vec2, Option<String>), points: usize) {
    let Some(Mark { mut tool, before }) = mark else { return };
    if points > tool.pts.len() || Arc::ptr_eq(&before, &app.session.doc) {
        return;
    }
    tool.hover = Some(p.clone());
    crate::sketch_dims::sync(&mut tool);
    tool.dims_focus = false;
    let drawn = Drawn { tool, sketch: app.session.active_sketch, before, after: app.session.doc.clone() };
    app.viewport.drawn = (!drawn.tool.dims.is_empty()).then(|| Box::new(drawn));
}

/// Draw the boxes of the last shape, and draw it again when its size was typed.
pub(crate) fn show(app: &mut SolveApp, ui: &mut egui::Ui, proj: &Proj) {
    let Some(mut drawn) = app.viewport.drawn.take() else { return };
    let current = app.session.active_sketch.is_some()
        && app.session.active_sketch == drawn.sketch
        && Arc::ptr_eq(&app.session.doc, &drawn.after)
        && app.viewport.draw_drag.is_none()
        && app.tool.as_ref().is_none_or(|t| t.cmd == drawn.tool.cmd && t.pts.is_empty());
    if !current {
        // A line's chain goes on from its end: its boxes wait, unseen, for the chain to stop.
        let chained = app.viewport.draw_drag.is_none()
            && Arc::ptr_eq(&app.session.doc, &drawn.after)
            && app.tool.as_ref().is_some_and(|t| t.cmd == "sketch.line" && drawn.tool.cmd == t.cmd && t.pts.iter().all(|p| p.1.is_some()));
        if chained {
            app.viewport.drawn = Some(drawn);
        } else {
            crate::sketch_dims_pad::close(ui.ctx(), drawn.tool.pts.len());
        }
        return;
    }
    let place = crate::sketch_dims::boxes(app, ui, proj, &mut drawn.tool, true);
    match place {
        Some(end) => redraw(app, drawn, end),
        None => app.viewport.drawn = Some(drawn),
    }
}

/// Take the shape back and draw it at its typed size. A size that cannot be drawn puts it back.
fn redraw(app: &mut SolveApp, mut drawn: Box<Drawn>, end: Vec2) {
    if let Err(error) = crate::sketch_dims::validate(app, &drawn.tool) {
        app.set_status(error, true);
        app.viewport.drawn = Some(drawn);
        return;
    }
    let undo = &app.session.undo;
    let Some(steps) = undo.iter().rposition(|step| Arc::ptr_eq(&step.doc, &drawn.before)).map(|at| undo.len() - at) else {
        return;
    };
    let running = app.tool.take();
    let mut undone = 0;
    while undone < steps && app.run("edit.undo", json!({})).is_ok() {
        undone += 1;
    }
    if undone == steps {
        app.tool = Some(drawn.tool.clone());
        crate::tools::place(app, (end, None));
    }
    app.tool = running;
    if app.viewport.drawn.is_some() {
        return;
    }
    let status = app.status.take();
    for _ in 0..undone {
        if app.run("edit.redo", json!({})).is_err() {
            return;
        }
    }
    app.status = status;
    drawn.after = app.session.doc.clone();
    app.viewport.drawn = Some(drawn);
}
