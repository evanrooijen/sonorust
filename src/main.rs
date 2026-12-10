#![forbid(unsafe_code)]

mod ui;
mod view;

use rune::{App, AppSpec, Chrome, Image, ImageCache};

const WINDOW_SIZE: (f32, f32) = (1000.0, 620.0);

struct Room {
    name: &'static str,
    group: Option<usize>,
    volume: u8,
    muted: bool,
}

struct Track {
    title: &'static str,
    artist: &'static str,
    duration: u16,
    artwork: Option<&'static [u8]>,
}

const TRACKS: [Track; 3] = [
    Track { title: "Weightless", artist: "Marconi Union", duration: 487, artwork: None },
    Track { title: "A Walk", artist: "Tycho", duration: 316, artwork: Some(include_bytes!("../assets/mock-cover.png")) },
    Track { title: "First Breath After Coma", artist: "Explosions in the Sky", duration: 563, artwork: None },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Repeat {
    Off,
    All,
    One,
}

impl Repeat {
    fn cycle(&mut self) {
        *self = match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        };
    }
}

struct Playback {
    track: usize,
    elapsed: u16,
    playing: bool,
    shuffle: bool,
    repeat: Repeat,
    next_tick: Option<f64>,
}

impl Playback {
    fn neighbor(&self, step: isize) -> Option<usize> {
        // Use a fixed permutation for the mock queue so snapshots are reproducible.
        let order = if self.shuffle { [1, 0, 2] } else { [0, 1, 2] };
        let position = order.iter().position(|&track| track == self.track).unwrap() as isize;
        let next = position + step;
        match self.repeat {
            Repeat::All => Some(order[next.rem_euclid(order.len() as isize) as usize]),
            _ => order.get(next as usize).copied(),
        }
    }

    fn skip(&mut self, step: isize) {
        if let Some(track) = self.neighbor(step) {
            self.track = track;
            self.elapsed = 0;
            self.next_tick = None;
        }
    }

    fn toggle(&mut self) {
        if self.elapsed == TRACKS[self.track].duration {
            self.elapsed = 0;
        }
        self.playing = !self.playing;
        self.next_tick = None;
    }

    fn tick(&mut self) {
        let duration = TRACKS[self.track].duration;
        self.elapsed = self.elapsed.saturating_add(1).min(duration);
        if self.elapsed == duration {
            if self.repeat == Repeat::One {
                self.elapsed = 0;
            } else if self.neighbor(1).is_some() {
                self.skip(1);
            } else {
                self.playing = false;
            }
        }
    }
}

struct State {
    rooms: [Room; 3],
    selected: usize,
    rooms_collapsed: bool,
    playback: Playback,
    artwork: [Option<Image>; TRACKS.len()],
}

impl Default for State {
    fn default() -> Self {
        Self {
            rooms: [
                Room { name: "Living Room", group: Some(0), volume: 44, muted: false },
                Room { name: "Kitchen", group: Some(0), volume: 26, muted: false },
                Room { name: "Office", group: None, volume: 37, muted: false },
            ],
            selected: 0,
            rooms_collapsed: false,
            artwork: Default::default(),
            playback: Playback {
                track: 1,
                elapsed: 104,
                playing: true,
                shuffle: false,
                repeat: Repeat::Off,
                next_tick: None,
            },
        }
    }
}

fn main() {
    App::new(AppSpec {
        min_size: Some((780.0, 440.0)),
        setup: Some(|s: &mut State, waker| {
            let cache = ImageCache::new(waker);
            s.artwork = TRACKS.each_ref().map(|track| track.artwork.map(|bytes| cache.load(bytes)));
        }),
        poll: Some(|s, now, tx| {
            let playback = &mut s.playback;
            if !playback.playing {
                return false;
            }
            let changed = playback.next_tick.is_some_and(|due| now >= due);
            if changed {
                playback.tick();
                playback.next_tick = None;
            }
            if playback.playing {
                let due = *playback.next_tick.get_or_insert(now + 1.0);
                tx.wake_at(due);
            }
            changed
        }),
        scenes: &[
            ("idle", |s: &mut State| s.selected = 2),
            ("rooms-collapsed", |s: &mut State| s.rooms_collapsed = true),
        ],
        ..AppSpec::new("Sonorust", WINDOW_SIZE, State::default, view::view)
    })
    .chrome(Chrome {
        full_size_content: false,
        ..Chrome::DEFAULT
    })
    .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn repeat_and_shuffle_change_mock_queue_playback() {
        let mut playback = State::default().playback;
        assert_eq!(playback.neighbor(1), Some(2));
        playback.shuffle = true;
        assert_eq!(playback.neighbor(1), Some(0));
        playback.track = 2;
        playback.elapsed = TRACKS[2].duration - 1;
        playback.tick();
        assert!(!playback.playing);

        playback.repeat.cycle();
        playback.toggle();
        playback.elapsed = TRACKS[2].duration - 1;
        playback.tick();
        assert_eq!(playback.track, 1);
        assert!(playback.playing);

        playback.repeat.cycle();
        playback.elapsed = TRACKS[1].duration - 1;
        playback.tick();
        assert_eq!((playback.track, playback.elapsed), (1, 0));
        playback.skip(1);
        assert_eq!(playback.track, 0);
    }

    #[test]
    fn grouped_rooms_share_transport_and_keep_independent_volume() {
        let mut rt = Runtime::new(State::default(), view::view, WINDOW_SIZE, Env {
            system_dark: true,
            scale: 1.0,
        });
        rt.frame(0.0);
        let click = |rt: &mut Runtime<State>, key: &str| {
            let (x, y) = rt.find(key).unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.0);
        };

        click(&mut rt, "playback-toggle");
        click(&mut rt, "Kitchen");
        assert_eq!(rt.state.selected, 1);
        click(&mut rt, "rooms-toggle");
        assert!(rt.find("Kitchen").is_none());
        assert!(rt.find("playback-toggle").is_some());
        click(&mut rt, "rooms-toggle");
        assert!(rt.find("Kitchen").is_some());
        assert_eq!(rt.state.selected, 1);
        assert!(!rt.state.playback.playing);
        click(&mut rt, "volume-1");
        assert_eq!(rt.state.rooms[0].volume, 44);
        assert_eq!(rt.state.rooms[1].volume, 50);
        click(&mut rt, "Office");
        assert_eq!(rt.state.selected, 2);
        click(&mut rt, "playback-toggle");
        assert!(!rt.state.playback.playing);
        click(&mut rt, "mute");
        assert!(rt.state.rooms[2].muted);
    }
}
