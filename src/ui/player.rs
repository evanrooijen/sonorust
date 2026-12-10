use rune::{El, col, el, icon, row};

use crate::{Repeat, State, TRACKS};

use super::controls::{button, mode_button, slider};
use super::icons::{MUSIC_NOTE, NEXT, PAUSE, PLAY, PREVIOUS, REPEAT, REPEAT_ONE, SHUFFLE, SPEAKER, SPEAKER_MUTED};
use super::{INK, MUTED, color, group_members, label};

pub(crate) fn player(s: &State) -> El {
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

fn timestamp(seconds: u16) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}
