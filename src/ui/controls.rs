use rune::{Drag, El, Icon, Phase, el, icon};

use crate::State;

use super::{ACCENT, INK, color};

pub(super) fn mode_button(key: &str, glyph: &'static Icon, label: &str, enabled: bool, active: bool, action: impl Fn(&mut State) + 'static) -> El {
    let control = button(key, glyph, label, enabled, false, action);
    if enabled && active {
        control.fill(color("#485b3d")).hover(color("#536849"))
    } else {
        control
    }
}

pub(super) fn button(key: &str, glyph: &'static Icon, accessible: &str, enabled: bool, primary: bool, action: impl Fn(&mut State) + 'static) -> El {
    let diameter = if primary { 42.0 } else { 34.0 };
    let mut control = el().key(key).role("button").label(accessible).focusable(enabled)
        .size(diameter, diameter).center().radius(diameter / 2.0)
        .child(icon(glyph, 18.0).color(color(if !enabled { "#777d75" } else if primary { "#1a2415" } else { INK })));
    if enabled {
        control = control.fill(color(if primary { ACCENT } else { "#2b3129" }))
            .hover(color(if primary { "#e5f7c7" } else { "#394137" }))
            .on_press(action);
    }
    control
}

pub(super) fn slider(key: impl Into<String>, name: impl Into<String>, width: f32, value: u16, max: u16, apply: impl Fn(&mut State, u16) + 'static) -> El {
    let travel = width - 10.0;
    let offset = travel * f32::from(value) / f32::from(max);
    el().key(key.into()).role("slider").label(name.into()).range_value(f64::from(value), 0.0, f64::from(max)).size(width, 20.0)
        .on_drag(move |s: &mut State, drag: &mut Drag, _| {
            if drag.phase != Phase::Up {
                let fraction = ((drag.x - 5.0) / travel).clamp(0.0, 1.0);
                apply(s, (fraction * f32::from(max)).round() as u16);
            }
        })
        .child(el().size(width, 4.0).absolute(0.0, 8.0).radius(2.0).fill(color("#41483f")))
        .child(el().size(offset + 5.0, 4.0).absolute(0.0, 8.0).radius(2.0).fill(color(ACCENT)))
        .child(el().size(10.0, 10.0).absolute(offset, 5.0).radius(5.0).fill(color(INK)))
}
