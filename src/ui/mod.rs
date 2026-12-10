mod controls;
mod icons;
mod player;
mod rooms;

pub(crate) use player::player;
pub(crate) use rooms::rooms_sidebar;

use rune::{Color, El, TextStyle, text};

use crate::State;

pub(crate) fn color(hex: &str) -> Color {
    rune::color::hex(hex).expect("valid UI color")
}

fn label(value: impl Into<String>, size: f32, weight: f32, ink: &str) -> El {
    text(value.into()).font(TextStyle::new(size, weight)).color(color(ink))
}

const INK: &str = "#f4f3ee";
const MUTED: &str = "#a3a5a0";
const ACCENT: &str = "#d5edab";
pub(crate) const LINE: &str = "#303330";

fn group_members(s: &State, index: usize) -> impl Iterator<Item = (usize, &'static str)> + '_ {
    let group = s.rooms[index].group;
    s.rooms.iter().enumerate().filter_map(move |(member, room)| {
        (group.is_some() && room.group == group).then_some((member, room.name))
    })
}
