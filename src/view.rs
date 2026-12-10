use rune::{Color, Cx, Drag, El, Icon, Phase, ScrollSpec, TextStyle, col, el, icon, row, text};

use crate::{Repeat, State, TRACKS};

fn color(hex: &str) -> Color {
    rune::color::hex(hex).expect("valid UI color")
}

fn label(value: impl Into<String>, size: f32, weight: f32, ink: &str) -> El {
    text(value.into()).font(TextStyle::new(size, weight)).color(color(ink))
}

const INK: &str = "#f4f3ee";
const MUTED: &str = "#a3a5a0";
const ACCENT: &str = "#d5edab";
const LINE: &str = "#303330";


static PREVIOUS: Icon = Icon {
    name: "previous-track",
    view: 24.0,
    body: r#"<path d="M5 5h2v14H5zM19 5v14L8 12z"/>"#,
};
static NEXT: Icon = Icon {
    name: "next-track",
    view: 24.0,
    body: r#"<path d="M17 5h2v14h-2zM5 5l11 7-11 7z"/>"#,
};
static PLAY: Icon = Icon {
    name: "play",
    view: 24.0,
    body: r#"<path d="M7 4l13 8-13 8z"/>"#,
};
static PAUSE: Icon = Icon {
    name: "pause",
    view: 24.0,
    body: r#"<rect x="6" y="5" width="4" height="14" rx="1"/><rect x="14" y="5" width="4" height="14" rx="1"/>"#,
};
static SPEAKER: Icon = Icon {
    name: "speaker",
    view: 24.0,
    body: r#"<path d="M3 9h4l5-4v14l-5-4H3z"/><path d="M15 9a4 4 0 0 1 0 6m2.5-8a7 7 0 0 1 0 10" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};
static SPEAKER_MUTED: Icon = Icon {
    name: "speaker-muted",
    view: 24.0,
    body: r#"<path d="M3 9h4l5-4v14l-5-4H3z"/><path d="m15 9 6 6m0-6-6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

static MUSIC_NOTE: Icon = Icon {
    name: "music-note",
    view: 24.0,
    body: r#"<path d="M10 5v10.5a3.5 2.5 0 1 0 2 2.25V9l7-1.6V3z"/>"#,
};

static SHUFFLE: Icon = Icon {
    name: "shuffle",
    view: 24.0,
    body: r#"<path d="M3 6h2c5 0 7 12 12 12h4m-3-3 3 3-3 3M3 18h2c5 0 7-12 12-12h4m-3-3 3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static REPEAT: Icon = Icon {
    name: "repeat",
    view: 24.0,
    body: r#"<path d="M20 11V8a3 3 0 0 0-3-3H4m3-3L4 5l3 3m-3 5v3a3 3 0 0 0 3 3h13m-3-3 3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static REPEAT_ONE: Icon = Icon {
    name: "repeat-one",
    view: 24.0,
    body: r#"<path d="M20 11V8a3 3 0 0 0-3-3H4m3-3L4 5l3 3m-3 5v3a3 3 0 0 0 3 3h13m-3-3 3 3-3 3M11 11l1.5-1v5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

static SIDEBAR: Icon = Icon {
    name: "rooms-sidebar",
    view: 24.0,
    body: r#"<rect x="3" y="5" width="18" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M9 5v14" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};

const ROOM_HEIGHT: f32 = 61.0;
const ROOM_GAP: f32 = 8.0;

fn group_members(s: &State, index: usize) -> impl Iterator<Item = (usize, &'static str)> + '_ {
    let group = s.rooms[index].group;
    s.rooms.iter().enumerate().filter_map(move |(member, room)| {
        (group.is_some() && room.group == group).then_some((member, room.name))
    })
}

pub(crate) fn view(s: &State, _: &mut Cx<State>) -> El {
    col().w_full().h_full().fill(color("#121512"))
        .child(row().w_full().grow(1.0).min_h(0.0)
            .child(rooms_sidebar(s))
            .child(el().w(1.0).h_full().fill(color(LINE))))
        .child(el().w_full().h(1.0).fill(color(LINE)))
        .child(player(s))
}

fn rooms_sidebar(s: &State) -> El {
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

fn player(s: &State) -> El {
    let index = s.selected;
    let room = &s.rooms[index];
    let has_media = room.group.is_some();
    let track = &TRACKS[s.playback.track];
    let title = if has_media { track.title } else { "Nothing playing" };
    let subtitle = if has_media { track.artist } else { room.name };
    let playing = has_media && s.playback.playing;
    let target = group_members(s, index).map(|(_, name)| name).collect::<Vec<_>>().join(" + ");
    let mut transport = col().w(304.0).gap(5.0).items_center();
    if has_media {
        transport = transport.child(label(&target, 11.5, 600.0, MUTED).truncate().w(288.0).align(rune::Align::Center));
    }
    let (repeat_icon, repeat_label) = match s.playback.repeat {
        Repeat::Off => (&REPEAT, "Repeat off"),
        Repeat::All => (&REPEAT, "Repeat all"),
        Repeat::One => (&REPEAT_ONE, "Repeat one"),
    };
    transport = transport.child(
        row().gap(8.0).center_y()
            .child(mode_button("shuffle", &SHUFFLE, if s.playback.shuffle { "Shuffle on" } else { "Shuffle off" }, has_media, s.playback.shuffle, |s| {
                s.playback.shuffle = !s.playback.shuffle;
            }))
            .child(button("previous", &PREVIOUS, "Previous track", has_media && s.playback.neighbor(-1).is_some(), false, |s| s.playback.skip(-1)))
            .child(button("playback-toggle", if playing { &PAUSE } else { &PLAY }, &format!("{} {}", if playing { "Pause" } else { "Play" }, if has_media { &target } else { room.name }), has_media, true, |s| s.playback.toggle()))
            .child(button("next", &NEXT, "Next track", has_media && s.playback.neighbor(1).is_some(), false, |s| s.playback.skip(1)))
            .child(mode_button("repeat", repeat_icon, repeat_label, has_media, s.playback.repeat != Repeat::Off, |s| s.playback.repeat.cycle())),
    );
    if has_media {
        transport = transport.child(
            row().gap(9.0).center_y()
                .child(label(timestamp(s.playback.elapsed), 11.0, 500.0, MUTED))
                .child(slider("seek", "Playback position", 204.0, s.playback.elapsed, track.duration, move |s, value| s.playback.elapsed = value))
                .child(label(timestamp(track.duration), 11.0, 500.0, MUTED)),
        );
    }

    let volume = col().w(202.0).gap(5.0)
        .child(label(format!("{} volume", room.name), 11.5, 600.0, MUTED))
        .child(
            row().gap(8.0).center_y()
                .child(button("mute", if room.muted { &SPEAKER_MUTED } else { &SPEAKER }, if room.muted { "Unmute room" } else { "Mute room" }, true, false, move |s| {
                    let room = &mut s.rooms[index];
                    room.muted = !room.muted;
                }))
                .child(slider(format!("volume-{index}"), format!("{} volume", room.name), 88.0, room.volume.into(), 100, move |s, value| {
                    if s.selected == index {
                        s.rooms[index].volume = value as u8;
                    }
                }))
                .child(label(format!("{}%", room.volume), 11.0, 500.0, MUTED)),
        );

    let mut cover = el().size(56.0, 56.0).center().radius(7.0)
        .fill(color("#343635"))
        .child(icon(&MUSIC_NOTE, 22.0).color(color("#8b8e8c")));
    if has_media {
        if let Some(artwork) = &s.artwork[s.playback.track] {
            cover = cover.child(
                el().size(56.0, 56.0).absolute(0.0, 0.0)
                    .clip_rounded(7.0).pixels(artwork.pixels()),
            );
        }
    }

    row().w_full().h(106.0).px(24.0).center_y().justify_between().fill(color("#1d211c"))
        .child(row().w(202.0).center_y().gap(12.0).child(cover)
            .child(col().grow(1.0).min_w(0.0).gap(5.0)
            .child(label(title, 16.0, 650.0, INK).w_full().truncate())
            .child(label(subtitle, 12.0, 450.0, MUTED).w_full().truncate())))
        .child(transport)
        .child(volume)
}

fn mode_button(key: &str, glyph: &'static Icon, label: &str, enabled: bool, active: bool, action: impl Fn(&mut State) + 'static) -> El {
    let control = button(key, glyph, label, enabled, false, action);
    if enabled && active {
        control.fill(color("#485b3d")).hover(color("#536849"))
    } else {
        control
    }
}

fn button(key: &str, glyph: &'static Icon, accessible: &str, enabled: bool, primary: bool, action: impl Fn(&mut State) + 'static) -> El {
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

fn slider(key: impl Into<String>, name: impl Into<String>, width: f32, value: u16, max: u16, apply: impl Fn(&mut State, u16) + 'static) -> El {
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

fn timestamp(seconds: u16) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
