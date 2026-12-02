//! Radio mode's waiting song through the link (task-354): the player starts it at the loop
//! end, and `Link::next_started` makes it the open song without sending anything; what the
//! panel did for the old song and did not send yet is dropped, not sent to the new song.
//! (The page's side, `App::web_radio_started` in `web.rs`, is wasm-only and has no native
//! test; it calls this.)

use std::path::{Path, PathBuf};
use std::sync::Arc;

use orb_engine::samples::SampleSet;
use orb_engine::song::Song;
use orb_engine::tables::Tables;
use orb_player::{Audio, CALL_FRAMES, Command};
use orb_ui::link::Link;
use orb_ui::model::{Event, Panel};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn samples() -> Arc<SampleSet> {
    rbm::standard::builtin_samples()
}

fn song(name: &str) -> Song {
    orb_ui::session::load_song(&root().join("tests/songs/diag/songs").join(name)).unwrap()
}

fn run(a: &mut Audio, calls: usize) {
    let mut out = vec![0i16; 2 * CALL_FRAMES];
    for _ in 0..calls {
        a.render_i16(&mut out);
    }
}

#[test]
fn a_started_waiting_song_drops_what_the_old_song_did_not_send() {
    let (mut link, mut audio) = Link::new(Arc::new(Tables::new()), Some(samples()));
    let mut panel = Panel::new();
    let old = song("303_slide_accent.rbs");
    link.load(&old, Some(samples()), &mut panel).unwrap();
    run(&mut audio, 2);
    link.send([
        Command::LoopStart(0),
        Command::LoopEnd(2 * 768),
        Command::LoopOn(true),
        Command::StopAtLoopEnd(true),
        Command::Play,
    ]);
    run(&mut audio, 1);
    let next = song("808_bass.rbs");
    link.queue_next(7, &next, Some(samples())).unwrap();
    assert_eq!(link.next_waiting(), Some(7));
    // not started yet: nothing is adopted
    assert!(!link.next_started(&next, &mut panel));
    let mut calls = 0;
    while link.player().snapshot().next_started != 7 {
        run(&mut audio, 1);
        calls += 1;
        assert!(calls < 300, "the waiting song did not start");
    }
    // a tempo change the panel made for the old song, not sent yet
    panel.events.push(Event::Set {
        id: "transport.tempo".into(),
        value: 99_000,
    });
    assert!(link.next_started(&next, &mut panel));
    assert!(panel.events.is_empty());
    assert_eq!(link.next_waiting(), None);
    assert!(!link.next_started(&next, &mut panel));
    link.sync(&mut panel);
    run(&mut audio, 2);
    link.sync(&mut panel);
    let s = *link.player().snapshot();
    assert!(s.playing && s.generation == 2, "{s:?}");
    assert_eq!(s.tempo, next.globals.tempo);
    assert_eq!(panel.transport.tempo, next.globals.tempo as i32);
    assert!(panel.transport.playing);
}

/// The tracks a fresh engine of `song` has (what the link holds for a song it loaded).
fn tracks_of(link: &Link, song: &Song) -> Vec<Vec<orb_engine::seq::Event>> {
    let e = link.rebuild_song(song).unwrap();
    (0..9).map(|t| e.frame.seq.events(t).to_vec()).collect()
}

/// Task-354 review round 2: the player started the waiting song while the open song was
/// edited, so the page keeps the open song (`App::web_radio_keep_edited`). The started song's
/// tracks must not become the open song's: Save and the reload write the open song's tracks.
#[test]
fn a_refused_waiting_song_leaves_the_open_songs_tracks() {
    let (mut link, mut audio) = Link::new(Arc::new(Tables::new()), Some(samples()));
    let mut panel = Panel::new();
    let old = song("303_slide_accent.rbs");
    let next = song("808_bass.rbs");
    link.load(&old, Some(samples()), &mut panel).unwrap();
    run(&mut audio, 2);
    link.send([
        Command::LoopStart(0),
        Command::LoopEnd(2 * 768),
        Command::LoopOn(true),
        Command::StopAtLoopEnd(true),
        Command::Play,
    ]);
    run(&mut audio, 1);
    link.refresh_tracks();
    let want = tracks_of(&link, &old);
    assert_ne!(want, tracks_of(&link, &next));
    assert_eq!(link.loaded_tracks().to_vec(), want);
    link.queue_next(7, &next, Some(samples())).unwrap();
    let mut calls = 0;
    while link.player().snapshot().next_started != 7 {
        run(&mut audio, 1);
        calls += 1;
        assert!(calls < 300, "the waiting song did not start");
    }
    run(&mut audio, 1);
    assert_eq!(link.player().tracks().generation, 2);
    // the page refuses it (the open song was edited): what Save reads stays the open song's
    link.refuse_next();
    assert_eq!(link.next_waiting(), None);
    link.refresh_tracks();
    assert_eq!(link.loaded_tracks().to_vec(), want);
    // the open song goes back into the player (`Link::reload`); its tracks are taken again
    let e = link.rebuild_song(&old).unwrap();
    link.reload(e, &mut panel);
    run(&mut audio, 2);
    link.sync(&mut panel);
    let s = *link.player().snapshot();
    assert!(!s.playing && s.generation == 3, "{s:?}");
    assert_eq!(link.player().tracks().generation, 3);
    assert_eq!(link.loaded_tracks().to_vec(), want);
}
