//! What every skill, trick and bite looks like: one line each. Below it how a body goes about it.
use super::{*, fx::*};
use Shot::*;

/// How the body moves.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Go {
    /// Draws and lets go, and the body gives.
    Draw,
    /// The same, into the sky.
    High,
    /// Back first, then in.
    Swing,
    /// From below and up.
    Toss,
    /// Up, and down with all its weight.
    Jump,
    /// Off the ground a little, with light in the hands.
    Spell,
    /// Chest out.
    Shout,
    /// Feet apart.
    Plant,
    /// Another event moves it.
    Move,
}
use Go::*;
/// How the body moves, seconds until the blow is on its way, what flies, the mark it leaves and how large that is, the sound it begins with and the one it lands with.
pub(super) type Look = (Go, f32, Option<Shot>, u8, f32, &'static str, &'static str);
/// A burn, a fall, a rock: nobody's blow.
pub(super) const PLAIN: Look = (Move, 0., None, SHOCK, 200., "", "thud");

pub(super) fn look(d: Deed, by: &Kind) -> Look {
    use Skill::*;
    match d {
        Deed::Skill(s) => match s {
            Shoot => (Draw, 0.12, Some(Arrow), PIERCE, 210., "ok", "thud"),
            Pin => (Draw, 0.14, Some(Low), PIERCE, 170., "ok", "latch"),
            Tumble => (Move, 0., None, SLASH, 250., "swish", "bite"),
            Watch => (Draw, 0.3, None, PIERCE, 190., "latch", "thud"),
            Volley => (High, 0.16, Some(Rain), PIERCE, 170., "ok", "thud"),
            Mark => (Draw, 0.1, Some(Dart), PIERCE, 120., "ok", "latch"),
            FireArrow => (Draw, 0.16, Some(Fire), SHOCK, 280., "ok", "blaze"),
            RopeArrow => (Draw, 0.14, Some(Rope), PIERCE, 190., "ok", "kay"),
            Hammer => (Swing, 0.15, None, SHOCK, 300., "swish", "slam"),
            Shield => (Plant, 0.2, None, SHOCK, 0., "shell", ""),
            Heave => (Toss, 0.16, None, SHOCK, 170., "fur", "thud"),
            Roar => (Shout, 0.12, None, SHOCK, 0., "sars", ""),
            Stomp => (Jump, 0.26, None, SHOCK, 170., "swish", "slam"),
            Brace => (Plant, 0.2, None, SHOCK, 0., "shell", ""),
            HammerThrow => (Draw, 0.18, Some(Shot::Hammer), SHOCK, 250., "swish", "slam"),
            Drag => (Draw, 0.16, Some(Hook), SLASH, 190., "latch", "bark"),
            Moonfire => (Spell, 0.2, Some(Moon), BLOOM, 290., "buyu", "blaze"),
            Blaze => (Spell, 0.18, None, SHOCK, 260., "blaze", "burn"),
            Dust => (Spell, 0.18, Some(Shot::Dust), HAZE, 200., "dust", "ruh"),
            Switch => (Spell, 0.16, None, BLOOM, 0., "buyu", ""),
            Frost => (Spell, 0.18, Some(Shard), ICE, 210., "kay-frost", "stone"),
            Unname => (Spell, 0.26, Some(Pull), SLASH, 230., "ruh", "bark"),
            Skill::Hex => (Spell, 0.2, Some(Curse), SMOKE, 230., "ruh", "buyu"),
            Mirror => (Spell, 0.18, None, BLOOM, 0., "can", ""),
        },
        Deed::Trick(t) => match t {
            Trick::Pounce => (Move, 0., None, BITE, 330., "swish", "bite"),
            Trick::Quake => (Jump, 0.26, None, SHOCK, 170., "sars", "slam"),
            Trick::Dust => (Spell, 0.18, Some(Shot::Dust), HAZE, 260., "wing", "dust"),
            Trick::Charge => (Swing, 0.03, None, SHOCK, 340., "", "slam"),
            Trick::Tongue => (Draw, 0.12, Some(Tongue), BITE, 210., "slurp", "thud"),
            Trick::Blaze => (Swing, 0.16, None, SHOCK, 280., "blaze", "burn"),
        },
        Deed::Bite => match by {
            Kind::Beast(b) => match b.body {
                Body::Fox => (Swing, 0.13, None, BITE, 250., "swish", "bite"),
                Body::Shell => (Swing, 0.24, None, SHOCK, 250., "kay", "slam"),
                Body::Moth => (Draw, 0.16, Some(Shot::Dust), HAZE, 190., "wing", "dust"),
                Body::Boar => (Toss, 0.17, None, SLASH, 280., "swish", "thud"),
                Body::Toad => (Draw, 0.16, Some(Spit), fx::VENOM, 210., "slurp", "slime"),
                Body::Newt => (Swing, 0.13, None, SLASH, 230., "spark", "burn"),
            },
            Kind::Person(_) => (Swing, 0.15, None, SLASH, 230., "swish", "thud"),
        },
    }
}
/// The sparks of what somebody does.
fn hue(d: Deed) -> [u32; 3] {
    match d {
        Deed::Skill(s) if s.class() == Class::Witch && s != Skill::Blaze => if s == Skill::Frost { [0xbfe8ff, WHITE, 0x8fc8f0] } else { [0xc9b0ff, 0xf4e6ff, 0x8a5cf0] },
        Deed::Skill(Skill::Blaze | Skill::FireArrow) | Deed::Trick(Trick::Blaze) => [0xffb04a, 0xff7a3c, 0xffe2a0],
        Deed::Trick(Trick::Dust) => [0xe3b6ff, 0xcf86f0, WHITE],
        _ => [GOLD, BONE, 0xffb04a],
    }
}

impl Show {
    /// Somebody winds up and strikes. Says when it lands.
    pub(super) fn cast(&mut self, id: u32, deed: Deed, h: Hex) -> f32 {
        let Some(a) = self.actor(id) else { return 0. };
        let (kind, from) = (a.kind, a.at);
        let whom = self.units.iter().find(|o| o.stands() && o.hex == h && o.id != id).map(|o| (o.id, o.at));
        let to = whom.map_or(spot(h), |o| o.1);
        self.part();
        let l @ (go, wind, shot, _, _, start, _) = look(deed, &kind);
        (self.striker, self.look) = (Some((id, deed)), l);
        self.cue(start, 0.5, 1.);
        if let Deed::Trick(t) = deed {
            self.say(id, t.name(), crate::icon::trick(t), GOLD);
            self.cry(id, Mood::Call, 0.4);
        }
        // Whatever this one wears that makes the blow what it is speaks up while it winds up.
        let mut late = 0.;
        while let Some(&Event::Fires(who, perk)) = self.queue.front() && who == id {
            self.queue.pop_front();
            late = self.fire(id, perk, late);
        }
        let wind = wind.max(late);
        let dir = (to - from).normalize_or_zero();
        let hue = hue(deed);
        let a = self.of(id).unwrap();
        a.toward(to);
        a.glance.1 = 0.;
        a.winding = false;
        // The hands are on that side, and about so high.
        let hand = from + vec2(a.look * 34., if a.man() { -76. } else { -48. });
        let lands = match go {
            Draw | High => {
                a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.24, Pose::Rest)]);
                a.spring = -1.2;
                a.lean(&[(0., -dir * 7., 24.), (wind, -dir * 17., 60.), (0.07, Vec2::ZERO, 12.)]);
                wind
            }
            Swing => {
                // The body is at its farthest when the blow lands.
                let far = from.distance(to);
                a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.24, Pose::Rest)]);
                a.spring = -1.2;
                a.lean(&[(0., -dir * 20., 26.), (wind, dir * (far * 0.5).min(64.), 75.), (0.13, Vec2::ZERO, 11.)]);
                wind + 0.035
            }
            Toss => {
                a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.28, Pose::Rest)]);
                a.spring = -2.6;
                a.lean(&[(0., dir * 14. + vec2(0., 6.), 26.), (wind, dir * 46. - vec2(0., 26.), 70.), (0.15, Vec2::ZERO, 10.)]);
                wind + 0.035
            }
            Jump => {
                a.act(&[(0., Pose::Leap), (wind, Pose::Hit), (0.3, Pose::Rest)]);
                a.travel([from], wind, 66.);
                wind
            }
            Spell => {
                a.act(&[(0., Pose::Wind), (wind, Pose::Hit), (0.3, Pose::Rest)]);
                a.jig = (HOP, 18.);
                a.lean(&[(0., -dir * 10., 20.), (wind, dir * 16., 50.), (0.12, Vec2::ZERO, 10.)]);
                self.ring(0., from, hue[2], 170.);
                self.burst(hand, 9, 90., &hue, -160.);
                wind
            }
            Shout => {
                a.act(&[(0., Pose::Wind), (wind, Pose::Leap), (0.4, Pose::Rest)]);
                a.lean(&[(0., vec2(-a.look * 12., 4.), 26.), (wind, vec2(a.look * 20., -8.), 50.), (0.35, Vec2::ZERO, 9.)]);
                wind
            }
            Plant => {
                a.act(&[(0., Pose::Wind), (0.34, Pose::Rest)]);
                a.spring = -2.4;
                self.puff(DUST, from + vec2(0., 12.), (70., 150.), 0.5, 0., 0.32);
                wind
            }
            Move => 0.,
        };
        let ties = |s: Shot| matches!(s, Rope | Hook | Tongue);
        let lands = lands + shot.map_or(0., |s| {
            let to = to - vec2(0., if s == Low { 4. } else { 52. });
            let from = match s { Rain => to + vec2(-150., -430.), Pull => return 0.1, _ => hand };
            let fly = s.pace(from.distance(to));
            self.bolts.push(Bolt { kind: s, from, to, age: -lands, fly, life: fly + if ties(s) { 0.34 } else { 0. }, whom: whom.filter(|_| ties(s)).map(|w| (id, w.0)) });
            fly
        });
        self.flourish(id, deed, (from, hand, to), lands);
        lands
    }
    /// What only this one deed has.
    fn flourish(&mut self, id: u32, deed: Deed, (from, hand, to): (Vec2, Vec2, Vec2), lands: f32) {
        let heavy = deed == Deed::Trick(Trick::Quake);
        match deed {
            Deed::Skill(Skill::Volley) => {
                // One goes up, five come down.
                self.bolts.push(Bolt { kind: Arrow, from: hand, to: hand + vec2((to.x - from.x) * 0.3, -520.), age: -0.16, fly: 0.2, life: 0.2, whom: None });
                for (i, d) in [vec2(-70., 30.), vec2(80., -26.), vec2(46., 44.), vec2(-44., -46.)].into_iter().enumerate() {
                    let end = to + d;
                    self.bolts.push(Bolt { kind: Rain, from: end + vec2(-150., -430.), to: end, age: -(lands - 0.17 + 0.025 * i as f32), fly: 0.2, life: 0.2, whom: None });
                    self.puff_in(lands + 0.03 + 0.025 * i as f32, DUST, end + vec2(0., 40.), (30., 90.), 0.5, 0., 0.3);
                }
            }
            Deed::Skill(Skill::Stomp) | Deed::Trick(Trick::Quake) => {
                self.puff_in(lands, CRACK, from + vec2(0., 8.), (220., if heavy { 380. } else { 300. }), 0.7, 0., 0.8);
                for i in 0..6 {
                    let d = Vec2::from_angle(i as f32 * 1.047) * vec2(126., 73.);
                    self.puff_in(lands + 0.012 * i as f32, DUST, from + d, (60., 150.), 0.6, 0., 0.4);
                }
                self.ring(lands, from, GOLD, if heavy { 460. } else { 340. });
                self.later.push((lands, Late::Shake(if heavy { 1.2 } else { 0.9 })));
                self.cue_in(lands, "slam", 0.7, 0.75);
            }
            Deed::Skill(Skill::Roar) => {
                for i in 0..3 { self.ring(lands + 0.09 * i as f32, from, GOLD, 420. + 170. * i as f32) }
                self.later.push((lands, Late::Shake(0.8)));
                self.cue_in(lands, "hart-call", 0.55, 0.62);
                // Whoever hears it gives way.
                for a in self.units.iter_mut().filter(|a| !a.man() && a.stands()) {
                    a.glance(from, 1.2);
                    a.lean(&[(lands + 0.04, (a.at - from).normalize_or_zero() * 20., 30.), (0.2, Vec2::ZERO, 9.)]);
                }
            }
            // It comes back to the hand.
            Deed::Skill(Skill::HammerThrow) => {
                let fly = Shot::Hammer.pace(hand.distance(to));
                self.bolts.push(Bolt { kind: Shot::Hammer, from: to - vec2(0., 52.), to: hand, age: -lands - 0.05, fly, life: fly, whom: None });
                self.cue_in(lands + 0.05 + fly, "latch", 0.4, 0.9);
            }
            Deed::Skill(Skill::Blaze) | Deed::Trick(Trick::Blaze) => {
                let dir = (to - from).normalize_or(Vec2::X);
                self.later.push((lands, Late::Shake(0.4)));
                for i in 0..3 { self.spray(hand + dir * 40. * i as f32, dir, 9, 620., &hue(deed)) }
            }
            Deed::Skill(Skill::Unname) => {
                // Something is pulled out of the body, back to the hand.
                self.bolts.push(Bolt { kind: Pull, from: to - vec2(0., 52.), to: hand, age: -lands, fly: 0.3, life: 0.3, whom: None });
            }
            Deed::Skill(Skill::Dust) | Deed::Trick(Trick::Dust) => self.puff_in(lands, HAZE, to - vec2(0., 40.), (70., 260.), 0.8, 0., 0.7),
            Deed::Skill(Skill::Hex) => {
                self.puff_in(lands, SMOKE, to - vec2(0., 50.), (60., 230.), 1., 0., 0.6);
                self.ring(lands, to, 0x8a5cf0, 190.);
                self.burst_in(lands, to - vec2(0., 50.), 14, 200., &hue(deed), 120.);
            }
            Deed::Trick(Trick::Pounce) => if let Some(a) = self.of(id) { a.spring = 2.6 },
            _ => {}
        }
    }
    /// What a deed leaves behind where it lands, besides its mark.
    pub(super) fn trace(&mut self, at: Vec2, dir: Vec2) {
        let Some((_, deed)) = self.striker else { return };
        match deed {
            Deed::Skill(Skill::FireArrow | Skill::Blaze | Skill::Moonfire) | Deed::Trick(Trick::Blaze) => self.burst(at - vec2(0., 40.), 18, 260., &hue(deed), -160.),
            Deed::Skill(Skill::Frost) => self.shed(0., at, -dir, ICE, 10, 300., 20.),
            Deed::Skill(Skill::Hammer | Skill::HammerThrow) | Deed::Trick(Trick::Charge) | Deed::Bite if self.look.3 == SHOCK => {
                self.spray(at - vec2(0., 50.), dir, 10, 520., &[GOLD, 0xfff0c0]);
                self.puff(DUST, at + vec2(0., 14.), (60., 170.), 0.5, 0., 0.32);
            }
            Deed::Bite if self.look.6 == "burn" => self.shed(0., at, dir, EMBER, 7, 280., 18.),
            Deed::Trick(Trick::Dust) | Deed::Skill(Skill::Dust) => self.burst(at - vec2(0., 60.), 16, 150., &hue(deed), -30.),
            _ => {}
        }
    }
}
