use rune::Icon;

pub(super) static PREVIOUS: Icon = Icon {
    name: "previous-track",
    view: 24.0,
    body: r#"<path d="M5 5h2v14H5zM19 5v14L8 12z"/>"#,
};
pub(super) static NEXT: Icon = Icon {
    name: "next-track",
    view: 24.0,
    body: r#"<path d="M17 5h2v14h-2zM5 5l11 7-11 7z"/>"#,
};
pub(super) static PLAY: Icon = Icon {
    name: "play",
    view: 24.0,
    body: r#"<path d="M7 4l13 8-13 8z"/>"#,
};
pub(super) static PAUSE: Icon = Icon {
    name: "pause",
    view: 24.0,
    body: r#"<rect x="6" y="5" width="4" height="14" rx="1"/><rect x="14" y="5" width="4" height="14" rx="1"/>"#,
};
pub(super) static SPEAKER: Icon = Icon {
    name: "speaker",
    view: 24.0,
    body: r#"<path d="M3 9h4l5-4v14l-5-4H3z"/><path d="M15 9a4 4 0 0 1 0 6m2.5-8a7 7 0 0 1 0 10" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};
pub(super) static SPEAKER_MUTED: Icon = Icon {
    name: "speaker-muted",
    view: 24.0,
    body: r#"<path d="M3 9h4l5-4v14l-5-4H3z"/><path d="m15 9 6 6m0-6-6 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub(super) static MUSIC_NOTE: Icon = Icon {
    name: "music-note",
    view: 24.0,
    body: r#"<path d="M10 5v10.5a3.5 2.5 0 1 0 2 2.25V9l7-1.6V3z"/>"#,
};

pub(super) static SHUFFLE: Icon = Icon {
    name: "shuffle",
    view: 24.0,
    body: r#"<path d="M3 6h2c5 0 7 12 12 12h4m-3-3 3 3-3 3M3 18h2c5 0 7-12 12-12h4m-3-3 3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
pub(super) static REPEAT: Icon = Icon {
    name: "repeat",
    view: 24.0,
    body: r#"<path d="M20 11V8a3 3 0 0 0-3-3H4m3-3L4 5l3 3m-3 5v3a3 3 0 0 0 3 3h13m-3-3 3 3-3 3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
pub(super) static REPEAT_ONE: Icon = Icon {
    name: "repeat-one",
    view: 24.0,
    body: r#"<path d="M20 11V8a3 3 0 0 0-3-3H4m3-3L4 5l3 3m-3 5v3a3 3 0 0 0 3 3h13m-3-3 3 3-3 3M11 11l1.5-1v5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(super) static SIDEBAR: Icon = Icon {
    name: "rooms-sidebar",
    view: 24.0,
    body: r#"<rect x="3" y="5" width="18" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M9 5v14" fill="none" stroke="currentColor" stroke-width="1.8"/>"#,
};
