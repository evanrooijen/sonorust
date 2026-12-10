use rune::{El, ScrollSpec, col, el, row};

use crate::{State, TRACKS};

use super::controls::button;
use super::icons::SIDEBAR;
use super::{ACCENT, INK, MUTED, color, group_members, label};

const ROOM_HEIGHT: f32 = 61.0;
const ROOM_GAP: f32 = 8.0;

pub(crate) fn rooms_sidebar(s: &State) -> El {
    let expanded = !s.rooms_collapsed;
    let toggle = button(
        "rooms-toggle",
        &SIDEBAR,
        if expanded { "Collapse room list" } else { "Expand room list" },
        true,
        false,
        |s| s.rooms_collapsed = !s.rooms_collapsed,
    ).expanded(expanded);
    let sidebar = col().w(if expanded { 258.0 } else { 58.0 }).h_full()
        .fill(color("#191c19")).pt(24.0);
    if !expanded {
        return sidebar.child(row().pl(12.0).child(toggle));
    }

    let mut rooms = col().w_full().grow(1.0).min_h(0.0).px(16.0).gap(ROOM_GAP)
        .child(label("Rooms", 13.0, 600.0, MUTED).ml(8.0).mb(4.0));
    let mut order: Vec<_> = (0..s.rooms.len()).collect();
    order.sort_by_key(|&index| group_members(s, index).next().map_or(index, |(first, _)| first));
    for (position, &index) in order.iter().enumerate() {
        let room = &s.rooms[index];
        let selected = s.selected == index;
        let grouped = room.group.is_some();
        let playing = grouped && s.playback.playing;
        let track = &TRACKS[s.playback.track];
        let subtitle = if grouped {
            format!("{} · {}", track.title, track.artist)
        } else {
            "Nothing playing".to_owned()
        };
        let other_rooms = group_members(s, index)
            .filter_map(|(member, name)| (member != index).then_some(name))
            .collect::<Vec<_>>().join(", ");
        let group_detail = if other_rooms.is_empty() {
            String::new()
        } else {
            format!(" · Grouped with {other_rooms}")
        };
        let status = match (grouped, playing) {
            (true, true) => " · Playing",
            (true, false) => " · Paused",
            _ => "",
        };
        let mut room_row = row().key(room.name).role("button")
                .label(format!("{} · {subtitle}{status}{group_detail}", room.name))
                .focusable(true).a11y_selected(selected).on_press(move |s: &mut State| s.selected = index)
                .w_full().h(ROOM_HEIGHT).radius(9.0).px(12.0).gap(11.0).center_y()
                .fill(color(if selected { "#303a2b" } else { "#191c19" }))
                .hover(color(if selected { "#374432" } else { "#252a24" }));
        let joins_group = |neighbor: Option<&usize>| {
            grouped && neighbor.is_some_and(|&other| s.rooms[other].group == room.group)
        };
        let midpoint = ROOM_HEIGHT / 2.0;
        let connector_height = midpoint + ROOM_GAP / 2.0;
        if joins_group(position.checked_sub(1).and_then(|previous| order.get(previous))) {
            room_row = room_row.child(el().size(1.0, connector_height)
                .absolute(15.5, -ROOM_GAP / 2.0).fill(color("#788a6c")));
        }
        if joins_group(order.get(position + 1)) {
            room_row = room_row.child(el().size(1.0, connector_height)
                .absolute(15.5, midpoint).fill(color("#788a6c")));
        }
        rooms = rooms.child(room_row
            .child(el().size(8.0, 8.0).radius(4.0).fill(color(if playing { ACCENT } else { "#555a54" })))
            .child(col().grow(1.0).min_w(0.0).gap(4.0)
                .child(label(room.name, 14.0, 630.0, INK))
                .child(label(subtitle, 11.5, 450.0, MUTED).w_full().truncate())));
    }

    sidebar
        .child(row().pl(12.0).gap(12.0).center_y().mb(26.0)
            .child(toggle)
            .child(label("Sonorust", 23.0, 670.0, INK)))
        .child(rooms.scroll(ScrollSpec::default()))
}
