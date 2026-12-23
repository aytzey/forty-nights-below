use crate::{game::{Game, Page}, show::Cue};
use bevy::{audio::Volume, platform::collections::HashMap, prelude::*};
use nights_rules::{NIGHTS, Stage};

/// What loops: the music, and the air of the place under it.
#[derive(Component)]
pub struct Loop(&'static str);
pub fn play(
    mut g: ResMut<Game>,
    server: Res<AssetServer>,
    mut commands: Commands,
    time: Res<Time>,
    mut playing: Query<(Entity, &Loop, Option<&mut AudioSink>)>,
    mut kept: Local<HashMap<String, Handle<AudioSource>>>,
) {
    // Every sound stays in memory, so a blow is heard in the frame it lands.
    if kept.is_empty() {
        for e in std::fs::read_dir(crate::assets().join("audio")).into_iter().flatten().flatten() {
            if let Some(n) = e.file_name().to_str().and_then(|n| n.strip_suffix(".wav")) {
                kept.insert(n.into(), server.load(format!("audio/{n}.wav")));
            }
        }
    }
    let run = g.run().filter(|r| g.page == Page::Run && !matches!(r.stage, Stage::End(_)));
    let track = match run.map(|r| r.night) {
        Some(NIGHTS..) => "audio/kalp.ogg",
        Some(11..=20 | 31..) => "audio/cark.ogg",
        _ => "audio/dip.ogg",
    };
    let air = run.and_then(|r| r.fight()).map(|f| ["audio/air-hollow.ogg", "audio/air-grotto.ogg", "audio/air-frost.ogg", "audio/air-brink.ogg"][f.board.place.min(3)]);
    // The music steps back while you judge.
    let hush = if g.asked > 0. { 0.14 } else { 0.3 };
    let wanted: Vec<(&'static str, f32)> = g.save.music.then_some((track, hush)).into_iter().chain(air.filter(|_| g.save.sound).map(|a| (a, 0.3))).collect();
    let mut start = wanted.clone();
    for (id, now, sink) in &mut playing {
        let goal = wanted.iter().find(|w| w.0 == now.0).map(|w| w.1);
        start.retain(|w| w.0 != now.0);
        if let Some(mut sink) = sink {
            let was = sink.volume().to_linear();
            let step = time.delta_secs() * 0.37;
            let volume = was + (goal.unwrap_or(0.) - was).clamp(-step, step);
            if goal.is_none() && volume <= 0.001 {
                commands.entity(id).despawn();
            } else if (volume - was).abs() > 0.00001 {
                sink.set_volume(Volume::Linear(volume));
            }
        } else if goal.is_none() {
            commands.entity(id).despawn();
        }
    }
    for (name, _) in start {
        commands.spawn((Loop(name), AudioPlayer::new(server.load(name)), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.))));
    }
    let on = g.save.sound;
    let mut due: Vec<Cue> = std::mem::take(&mut g.sounds).into_iter().map(|s| (s, 0.5, 1.)).collect();
    due.append(&mut g.cues);
    // The same sound twice in one frame is one sound, the louder one.
    due.sort_by(|a, b| a.0.cmp(b.0).then(b.1.total_cmp(&a.1)));
    due.dedup_by_key(|c| c.0);
    for (name, loud, speed) in due.into_iter().filter(|_| on) {
        let Some(h) = kept.get(name) else { continue };
        commands.spawn((AudioPlayer::new(h.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(loud)).with_speed(speed)));
    }
}
