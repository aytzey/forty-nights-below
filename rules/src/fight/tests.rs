//! Every skill, trick, part, quirk, nature, wild thing, gift and ground in a small fight of its own.
use super::*;

/// A field of a few letters: A, W and H are an archer, a warden and a witch, f s m b t n young beasts of each body, # rock, ~ water, ^ thorns, * ice, o a pit.
/// Everybody has 30 HP, people hit for 4 and beasts for 3, nothing is critical by chance and nobody runs. The left edge of the field hurts whoever is pushed against it.
struct Field(Fight);
const LETTERS: &str = "AWHfsmbtn";
/// Rows from the top, parted by spaces, and who acts in which order this round.
fn field(rows: &str, order: &str) -> Field {
    let mut f = Fight {
        fire: vec![0; CELLS], board: Board { tiles: vec![Tile::Ground; CELLS], start: Hex(0, 2), shape: 0, place: 0, view: 0 }, units: vec![], round: 1, queue: vec![], dark: false, lost: false, again: false,
        more: false, seen: 0, gentle: false, over: None, dice: Dice(7), luck: Luck::Set(0), ev: vec![], slain: vec![],
    };
    for (y, row) in rows.split(' ').enumerate() {
        for (x, c) in row.chars().enumerate() {
            let at = Hex(x as i32, y as i32);
            f.board.tiles[at.idx()] = match c { '#' => Tile::Rock, '~' => Tile::Water, '^' => Tile::Thorn, '*' => Tile::Ice, 'o' => Tile::Pit, _ => Tile::Ground };
            let Some(k) = LETTERS.find(c) else { continue };
            let u = if k < 3 {
                let class = CLASSES[k];
                let s = class.skills();
                let p = Person { id: FOLK + k as u32, name: k as u8, class, look: 0, nature: Nature::Brave, good: Quirk::LuckyCoin, flaw: Quirk::SweetTooth, skills: [s[0], s[1], s[2], s[3]], parts: [None; 6], hp: 30, fear: 0, broken: false, dead: false, trips: 0, kills: 0 };
                Figure { max: 30, lo: 4, hi: 4, ..Figure::of_person(&p, at) }
            } else {
                Figure { max: 30, hp: 30, lo: 3, hi: 3, ..Figure::of_beast(&Beast::new(k as u32, BODIES[k - 3]), Role::Plain, at) }
            };
            f.units.push(u);
        }
    }
    f.queue = order.chars().map(|c| Slot { id: id(c), second: false }).collect();
    let mut all = Field(f);
    let first = all.no(order.chars().next().unwrap());
    all.0.begin(first, false);
    all.0.ev.clear();
    all
}
fn id(c: char) -> u32 {
    let k = LETTERS.find(c).unwrap() as u32;
    if k < 3 { FOLK + k } else { k }
}
impl Field {
    fn no(&self, c: char) -> usize {
        self.0.units.iter().position(|u| u.id == id(c)).unwrap()
    }
    /// Somebody, to look at or to change.
    fn u(&mut self, c: char) -> &mut Figure {
        let i = self.no(c);
        &mut self.0.units[i]
    }
    fn p(&mut self, c: char) -> &mut Person {
        let Kind::Person(p) = &mut self.u(c).kind else { panic!("{c} is a beast") };
        p
    }
    fn b(&mut self, c: char) -> &mut Beast {
        let Kind::Beast(b) = &mut self.u(c).kind else { panic!("{c} is a person") };
        b
    }
    fn wear(&mut self, c: char, b: Body, p: Place) -> &mut Self {
        self.p(c).parts[p as usize] = Some(b);
        self
    }
    fn hp(&mut self, c: char) -> i32 {
        self.u(c).hp
    }
    fn at(&mut self, c: char) -> (i32, i32) {
        let h = self.u(c).at;
        (h.0, h.1)
    }
    /// Uses this skill from where they stand on a hex.
    fn on(&mut self, c: char, s: Skill, h: Hex) -> Result<Vec<Event>, &'static str> {
        self.p(c).skills[1] = s;
        self.u(c).rest[1] = 0;
        let at = self.u(c).at;
        self.0.act(Act::Do(at, Some((1, h))))
    }
    fn does(&mut self, c: char, s: Skill, t: char) -> Vec<Event> {
        let h = self.u(t).at;
        self.on(c, s, h).unwrap()
    }
    fn walks(&mut self, c: char, x: i32, y: i32) -> Vec<Event> {
        assert_eq!(self.0.next(), Next::You(id(c)));
        self.0.act(Act::Do(Hex(x, y), None)).unwrap()
    }
    /// The beast whose turn it is does what it wants.
    fn step(&mut self, c: char) -> Vec<Event> {
        assert_eq!(self.0.next(), Next::Other(id(c)));
        self.0.step()
    }
    fn wants(&mut self, c: char, t: char) -> &mut Self {
        self.u(c).want = Some(id(t));
        self
    }
}

mod skills {
    use super::*;

    #[test]
    fn archer() {
        // Shoot: 2 to 4 hexes, not a neighbour.
        let mut x = field("A.f....s", "Afs");
        assert!(x.on('A', Skill::Shoot, Hex(7, 0)).is_err());
        x.does('A', Skill::Shoot, 'f');
        assert_eq!(x.hp('f'), 28, "4 halved, a fox is swift");
        let mut x = field("Ab", "Ab");
        assert!(x.on('A', Skill::Shoot, Hex(1, 0)).is_err());
        // Pin: it stands where it stood after its next turn, and walks again after that.
        let mut x = field(".A...b", "Ab");
        x.wants('b', 'A').does('A', Skill::Pin, 'b');
        x.step('b');
        assert_eq!((x.hp('b'), x.at('b'), x.hp('A')), (26, (5, 0), 30));
        x.walks('A', 1, 0);
        x.step('b');
        assert_eq!(x.hp('A'), 27);
        // Tumble: over it, 2 harder.
        let mut x = field(".Ab.", "Ab");
        x.does('A', Skill::Tumble, 'b');
        assert_eq!((x.at('A'), x.hp('b')), ((3, 0), 24));
        let mut x = field(".Ab#", "Ab");
        assert!(x.on('A', Skill::Tumble, Hex(2, 0)).is_err());
        // Watch: shot where it comes near, and its turn is over. Only the first.
        let mut x = field("A......b .......s", "Abs");
        x.on('A', Skill::Watch, Hex(0, 0)).unwrap();
        x.step('b');
        assert_eq!((x.hp('b'), x.at('b').0 >= 4, x.u('A').watch), (24, true, false));
        x.step('s');
        assert_eq!(x.hp('s'), 30);
        // It lost one turn, not two.
        x.walks('A', 0, 0);
        assert!(x.step('b').iter().any(|e| matches!(e, Event::Walk(..))));
        // A leap is seen too.
        let mut x = field("A....f", "Af");
        x.b('f').age = 1;
        x.wants('f', 'A').on('A', Skill::Watch, Hex(0, 0)).unwrap();
        x.step('f');
        assert_eq!((x.hp('f'), x.hp('A')), (27, 30));
        // Volley: it and whoever is beside it.
        let mut x = field("A..bs..n", "Absn");
        x.does('A', Skill::Volley, 'b');
        assert_eq!((x.hp('b'), x.hp('s'), x.hp('n')), (26, 26, 30));
        // Mark: three hits, whoever's.
        let mut x = field("A....... .Wb..H", "AHWb");
        x.does('A', Skill::Mark, 'b');
        x.does('H', Skill::Moonfire, 'b');
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.hp('b'), x.u('b').marked), (30 - 8 - 8, 1));
        // Fire Arrow: burns the beast and the ground, and it goes on burning for two turns.
        let mut x = field("A..b", "Ab");
        x.does('A', Skill::FireArrow, 'b');
        assert_eq!((x.hp('b'), x.u('b').burning), (30 - 4 - BURN, true));
        // Rope Arrow.
        let mut x = field("A...b", "Ab");
        x.does('A', Skill::RopeArrow, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((1, 0), 27));
    }
    #[test]
    fn warden() {
        let mut x = field("Wb..", "Wb");
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((2, 0), 26));
        // Shield: blows at a neighbour hit him for half, arrows don't care.
        let mut x = field(".WA..b", "Wb");
        x.wants('b', 'A').on('W', Skill::Shield, Hex(1, 0)).unwrap();
        x.step('b');
        assert_eq!((x.hp('A'), x.hp('W')), (30, 28));
        let mut x = field("WA..t", "Wt");
        x.wants('t', 'A').on('W', Skill::Shield, Hex(0, 0)).unwrap();
        x.step('t');
        assert_eq!((x.hp('A'), x.hp('W')), (30 - 3 - VENOM, 30), "and what its spit leaves");
        // Heave: over the shoulder, and hurt.
        let mut x = field("..Wb", "Wb");
        x.does('W', Skill::Heave, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((0, 0), 24));
        // A friend isn't hurt.
        let mut x = field("..WA", "Wb");
        x.0.units.push(Figure { hp: 30, ..Figure::of_beast(&Beast::new(6, Body::Boar), Role::Plain, Hex(7, 4)) });
        x.does('W', Skill::Heave, 'A');
        assert_eq!((x.at('A'), x.hp('A')), ((0, 0), 30));
        // Roar beats every other wish.
        let mut x = field("........ ........ .WsA", "Ws");
        x.wants('s', 'A').on('W', Skill::Roar, Hex(1, 2)).unwrap();
        assert_eq!(x.0.intent(id('s')).unwrap().on, id('W'));
        x.step('s');
        assert_eq!((x.hp('A'), x.hp('W')), (30, 28));
        // Stomp: everybody beside him, and away with them.
        let mut x = field(".bWs", "Wbs");
        x.on('W', Skill::Stomp, Hex(2, 0)).unwrap();
        assert_eq!((x.hp('b'), x.hp('s'), x.at('b'), x.at('s')), (26, 28, (0, 0), (4, 0)));
        // Brace: half, and firm.
        let mut x = field("W.b", "WbW");
        x.wants('b', 'W').on('W', Skill::Brace, Hex(0, 0)).unwrap();
        x.step('b');
        assert_eq!((x.hp('W'), x.at('W')), (28, (0, 0)));
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 23, "3 harder");
        // Hammer Throw: two or three hexes.
        let mut x = field("W.b..", "Wb");
        x.does('W', Skill::HammerThrow, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((3, 0), 27));
        // Drag: foes hurt, friends not.
        let mut x = field("W..b", "Wb");
        x.does('W', Skill::Drag, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((1, 0), 27));
        let mut x = field("W..A...b", "Wb");
        x.does('W', Skill::Drag, 'A');
        assert_eq!((x.at('A'), x.hp('A')), ((1, 0), 30));
    }
    #[test]
    fn witch() {
        // Moonfire: 2 to everybody beside it, friends too.
        let mut x = field("H.bs .W", "Hbs");
        x.does('H', Skill::Moonfire, 'b');
        assert_eq!((x.hp('b'), x.hp('s'), x.hp('W')), (26, 28, 28));
        // Blaze: three hexes in a line.
        let mut x = field("H.b.s", "Hsb");
        x.on('H', Skill::Blaze, Hex(1, 0)).unwrap();
        assert_eq!((x.hp('b'), x.hp('s'), x.u('b').burning), (24, 30, true));
        assert!(x.0.fire[1] > 0 && x.0.fire[3] > 0 && x.0.fire[4] == 0);
        // Dust: two turns, or until something hurts it.
        let mut x = field(".H..b", "Hb");
        x.wants('b', 'H').does('H', Skill::Dust, 'b');
        assert_eq!(x.0.next(), Next::You(id('H')), "its turn has passed");
        x.walks('H', 1, 0);
        assert_eq!((x.0.next(), x.hp('H')), (Next::You(id('H')), 30));
        x.walks('H', 1, 0);
        x.step('b');
        assert_eq!(x.hp('H'), 27);
        let mut x = field("H..b", "HHb");
        x.does('H', Skill::Dust, 'b');
        assert!(x.does('H', Skill::Moonfire, 'b').contains(&Event::Wakes(id('b'))));
        // Switch.
        let mut x = field("H..b", "Hb");
        x.does('H', Skill::Switch, 'b');
        assert_eq!((x.at('H'), x.at('b'), x.u('b').pinned), ((3, 0), (0, 0), true));
        // Frost: ice, and it slips one hex farther.
        let mut x = field("H..b....", "Hb");
        x.does('H', Skill::Frost, 'b');
        assert_eq!((x.hp('b'), x.at('b').0), (27, 5));
        assert_eq!(x.0.board.tile(Hex(4, 0)), Tile::Ice);
        // Unname.
        let mut x = field("H..b", "Hb");
        (x.b('b').gift, x.b('b').wild) = (Some(Gift::Swift), Some(Wild::TwoHeaded));
        x.does('H', Skill::Unname, 'b');
        assert_eq!((x.b('b').gift, x.b('b').wild), (Some(Gift::Swift), None));
        x.0.queue.insert(0, Slot { id: id('H'), second: false });
        x.does('H', Skill::Unname, 'b');
        assert_eq!(x.b('b').gift, None);
        // Hex: poison, and 2 more from every hit.
        let mut x = field("H..b.... W", "HHb");
        x.does('H', Skill::Hex, 'b');
        x.does('H', Skill::Moonfire, 'b');
        assert_eq!(x.hp('b'), 30 - 6 - VENOM - 1);
        // Mirror: the next hit goes back, once.
        let mut x = field("H.A.b", "Hb");
        x.wants('b', 'A').does('H', Skill::Mirror, 'A');
        x.step('b');
        assert_eq!((x.hp('A'), x.hp('b')), (30, 27));
    }
}

#[test]
fn tricks() {
    // Pounce: 5 hexes over anything, and 1 harder.
    let mut x = field(".A..#f", "fA");
    x.b('f').age = 1;
    x.wants('f', 'A');
    let said = x.0.intent(id('f')).unwrap();
    assert_eq!((said.deed, said.most), (Deed::Trick(Trick::Pounce), 4));
    x.step('f');
    assert_eq!((x.hp('A'), x.u('f').at.dist(Hex(1, 0))), (26, 1));
    // Quake: everybody beside it, 1 less, and away with them.
    let mut x = field("........ ..AsW", "sAW");
    x.b('s').age = 1;
    x.wants('s', 'A').step('s');
    assert_eq!((x.hp('A'), x.hp('W'), x.at('A'), x.at('W')), (28, 28, (1, 1), (5, 1)));
    // Dust: one turn.
    let mut x = field(".A..m", "mA");
    x.b('m').age = 1;
    x.wants('m', 'A');
    assert!(x.step('m').contains(&Event::Skips(id('A'))));
    // Charge: a straight line, 2 harder, and pushes one more.
    let mut x = field("..A..b", "bA");
    x.b('b').age = 1;
    x.wants('b', 'A').step('b');
    assert_eq!((x.hp('A'), x.at('A')), (25, (0, 0)));
    // Tongue: to its side.
    let mut x = field(".A...t", "tA");
    x.b('t').age = 1;
    x.wants('t', 'A').step('t');
    assert_eq!(x.hp('A'), 30 - 3 - VENOM);
    let (a, t) = (x.u('A').at, x.u('t').at);
    assert_eq!(a.dist(t), 1);
    // Blaze: three hexes burn, people and all.
    let mut x = field(".AW.n", "nAW");
    x.b('n').age = 1;
    x.wants('n', 'W').step('n');
    assert_eq!((x.hp('A'), x.hp('W')), (30 - 3 - BURN, 27));
    // A trick rests for two turns after it, and the sign knows.
    let mut x = field(".A..m", "mA");
    x.b('m').age = 1;
    x.wants('m', 'A').step('m');
    for deed in [Deed::Bite, Deed::Bite, Deed::Trick(Trick::Dust)] {
        x.u('A').asleep = false;
        assert_eq!(x.0.intent(id('m')).unwrap().deed, deed);
        x.walks('A', 1, 0);
        x.step('m');
    }
}
#[test]
fn wild_things() {
    use Wild::*;
    let bites = |w: Wild| { let mut x = field(".A.s.... .W", "sAW"); x.b('s').wild = Some(w); x.wants('s', 'A').step('s'); x };
    // Two heads: two different ones.
    let mut x = bites(TwoHeaded);
    assert_eq!((x.hp('A'), x.hp('W')), (27, 27));
    // Leeching heals half of it.
    let mut x = field(".As", "sA");
    (x.b('s').wild, x.u('s').hp) = (Some(Leeching), 10);
    x.step('s');
    assert_eq!(x.hp('s'), 12);
    // Glass: double, both ways.
    let mut x = bites(Glass);
    assert_eq!(x.hp('A'), 24);
    x.does('A', Skill::Tumble, 's');
    assert_eq!(x.hp('s'), 30 - 6, "6 halved by the shell and doubled by the glass");
    // Moonmad: whoever is nearest, a friend too.
    let mut x = field(".A.sb", "sAb");
    x.b('s').wild = Some(Moonmad);
    x.wants('s', 'A').step('s');
    assert_eq!((x.hp('A'), x.hp('b')), (30, 27));
    // Giant and Moonmad in numbers.
    let (plain, of) = (Figure::of_beast(&Beast::new(1, Body::Boar), Role::Plain, Hex(0, 0)), |w| Figure::of_beast(&Beast { wild: Some(w), ..Beast::new(1, Body::Boar) }, Role::Plain, Hex(0, 0)));
    let g = of(Giant);
    assert_eq!((g.max, g.lo, g.hi, g.steps), (plain.max + 8, plain.lo + 1, plain.hi + 1, plain.steps - 1));
    assert_eq!((of(Moonmad).lo, of(Moonmad).hi), (plain.lo + 2, plain.hi + 2));
    // Swollen: 4 to everybody beside it.
    let mut x = field(".AbsW", "AbsW");
    (x.b('b').wild, x.u('b').hp) = (Some(Swollen), 1);
    x.does('A', Skill::Pin, 'b');
    assert_eq!((x.hp('A'), x.hp('s'), x.hp('W')), (26, 26, 30));
    // Two hearts: once, with half its HP.
    let mut x = field("AAb", "AAAb");
    x.0.units.remove(1);
    (x.b('b').wild, x.u('b').hp) = (Some(TwoHearted), 1);
    x.does('A', Skill::Pin, 'b');
    assert_eq!((x.hp('b'), x.u('b').up), (15, true));
    x.u('b').hp = 1;
    x.does('A', Skill::Pin, 'b');
    assert!(!x.u('b').up);
    // Golden: runs at the first scratch.
    let mut x = field("A..b", "Ab");
    (x.b('b').wild, x.0.luck) = (Some(Golden), Luck::Real);
    let ev = x.does('A', Skill::Shoot, 'b');
    assert!(ev.contains(&Event::Runs(id('b'))));
}
#[test]
fn gifts() {
    let given = |g: Gift| Figure::of_beast(&Beast { gift: Some(g), ..Beast::new(1, Body::Toad) }, Role::Plain, Hex(0, 0));
    let plain = Figure::of_beast(&Beast::new(1, Body::Toad), Role::Plain, Hex(0, 0));
    let swift = given(Gift::Swift);
    assert_eq!((swift.steps, swift.speed), (plain.steps + 2, plain.speed + 3));
    assert_eq!((given(Gift::Tusks).lo, given(Gift::Tusks).hi), (plain.lo + 1, plain.hi + 1));
    assert!(given(Gift::Wings).firm() && given(Gift::Wings).flies());
    // What halves what.
    for (g, s, much) in [(Gift::Swift, Skill::Shoot, 2), (Gift::Shell, Skill::HammerThrow, 2), (Gift::Ember, Skill::Moonfire, 2), (Gift::Venom, Skill::Shoot, 4)] {
        let c = ['A', 'W', 'H'][s.class() as usize];
        let mut x = field(&format!("{c}.b"), &format!("{c}b"));
        x.b('b').gift = Some(g);
        x.does(c, s, 'b');
        assert_eq!(x.hp('b'), 30 - much, "{g:?}");
    }
    // What a bite leaves behind.
    let bitten = |g: Gift| { let mut x = field("....As", "sAs"); x.b('s').gift = Some(g); x.step('s'); x };
    assert_eq!(bitten(Gift::Venom).u('A').poison, VENOM - 1);
    assert_eq!(bitten(Gift::Ember).hp('A'), 27 - BURN);
    assert_eq!(bitten(Gift::Tusks).at('A'), (3, 0));
    // Nobody burns or poisons those who were born with it.
    let mut x = field("A..n....", "An");
    x.does('A', Skill::FireArrow, 'n');
    assert!(!x.u('n').burning);
}
#[test]
fn natures() {
    let mut x = field("Wb", "Wb");
    x.p('W').nature = Nature::Hothead;
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 25);
    // Joker: a kill takes 1 fear from everybody, and 1 more from whoever did it.
    let mut x = field("WbA....s", "Wbs");
    (x.p('W').nature, x.u('b').hp, x.u('A').fear, x.u('W').fear) = (Nature::Joker, 1, 5, 5);
    x.does('W', Skill::Hammer, 'b');
    assert_eq!((x.u('A').fear, x.u('W').fear), (4, 3));
    // Loyal: takes it for a neighbour on the Edge.
    let mut x = field(".AWs", "sAW");
    (x.p('W').nature, x.u('A').hp) = (Nature::Loyal, 0);
    x.u('s').reach = 2;
    x.wants('s', 'A').step('s');
    assert_eq!((x.hp('A'), x.hp('W')), (0, 27));
    // Stubborn: the first 2 fear.
    let mut x = field("A..b", "Ab");
    let of = |n| Figure::of_person(&Person { nature: n, ..*field("A.b", "A").p('A') }, Hex(0, 0));
    *x.u('A') = of(Nature::Stubborn);
    let i = x.no('A');
    x.0.dread(i, 3);
    x.0.dread(i, 2);
    assert_eq!(x.u('A').fear, 3);
    assert_eq!(of(Nature::Coward).steps, of(Nature::Brave).steps + 1);
    // How many break and how many rise.
    let rises = |n: Nature| (0..600).filter(|&k| { let mut x = field("A..b", "Ab"); x.p('A').nature = n; (x.0.luck, x.u('A').fear) = (Luck::Real, 9); x.0.reseed(k); let i = x.no('A'); x.0.dread(i, 1); x.u('A').risen }).count();
    assert!((160..240).contains(&rises(Nature::Loyal)) && (360..440).contains(&rises(Nature::Brave)));
    // What they do when they have broken.
    let broken = |n: Nature| { let mut x = field("...AW..s", "AWs"); x.p('A').nature = n; (x.u('A').broken, x.0.lost, x.u('W').hp) = (true, true, 20); let ev = x.step('A'); (x, ev) };
    assert_eq!(broken(Nature::Coward).0.at('A').0, 0);
    let (mut x, _) = broken(Nature::Hothead);
    assert_eq!(x.hp('W'), 15);
    let (mut x, _) = broken(Nature::Joker);
    assert_eq!((x.u('A').fear, x.u('W').fear), (1, 1));
    assert!(broken(Nature::Greedy).1.iter().all(|e| !matches!(e, Event::Walk(..) | Event::Cast(..))));
}
#[test]
fn quirks() {
    use Quirk::*;
    let with = |q: Quirk, dark: bool| { let mut x = field("W.b", "Wb"); (x.p('W').good, x.0.dark) = (q, dark); x };
    assert_eq!(with(LeftHanded, false).0.odds(id('W'), id('b')), CRITICAL + 10);
    // Night Eyes.
    let mut x = with(NightEyes, true);
    x.does('W', Skill::HammerThrow, 'b');
    assert_eq!(x.hp('b'), 25);
    // Big Hands.
    let mut x = with(BigHands, false);
    x.does('W', Skill::HammerThrow, 'b');
    assert_eq!(x.at('b'), (4, 0));
    // A grudge against whoever got away, a poacher's hand for whoever runs.
    let mut x = with(Grudge, false);
    x.b('b').away = 1;
    x.does('W', Skill::HammerThrow, 'b');
    assert_eq!(x.hp('b'), 24);
    let mut x = with(Poacher, false);
    x.u('b').runs = Some(1);
    x.does('W', Skill::HammerThrow, 'b');
    assert_eq!(x.hp('b'), 24);
    // Last of Nine, while a friend is down.
    let mut x = field("W.b....A", "Wb");
    (x.p('W').good, x.u('A').hp) = (LastOfNine, 0);
    x.does('W', Skill::HammerThrow, 'b');
    assert_eq!(x.hp('b'), 24);
    // Lucky Coin: the first blow on the Edge never kills.
    for k in 0..200 {
        let mut x = field("..As", "sA");
        (x.u('A').hp, x.0.luck) = (0, Luck::Real);
        x.0.reseed(k);
        assert!(x.step('s').contains(&Event::Coin(id('A'), true)));
    }
    // Hums: friends beside them.
    let mut x = field("WA.....s", "WsWA");
    (x.p('W').good, x.u('A').fear) = (Hums, 5);
    x.walks('W', 0, 0);
    x.step('s');
    assert_eq!(x.u('A').fear, 4);
    // Too Tall.
    let mut x = field("A...t", "tA");
    x.p('A').flaw = TooTall;
    x.step('t');
    assert_eq!(x.hp('A'), 30 - 4 - VENOM);
    // Light Sleeper.
    let mut x = field(".A..m", "mA");
    (x.p('A').flaw, x.b('m').age) = (LightSleeper, 1);
    x.step('m');
    assert!(!x.u('A').asleep);
    // In numbers.
    let of = |q| { let mut p = *field("A.b", "A").p('A'); p.flaw = q; (p.max_hp(), Figure::of_person(&p, Hex(0, 0))) };
    let (hp, plain) = of(SweetTooth);
    assert_eq!((of(OldWound).0, of(BellDeaf).1.speed < plain.speed, of(WeakLungs).1.steps), (hp - 4, true, plain.steps - 1));
}
#[test]
fn ground() {
    // Pushed against rock, the edge, somebody else.
    let mut x = field("Wb#", "Wb");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 26 - SLAM);
    let mut x = field("Wbs", "Wbs");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!((x.hp('b'), x.hp('s')), (26 - SLAM, 30 - SLAM));
    // Thorns, walked into and pushed into. Nobody walks through them who can go round.
    let mut x = field("Wb^", "Wb");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 26 - THORN);
    let mut x = field("A^......", "A");
    x.0.queue.push(Slot { id: id('A'), second: false });
    assert_eq!(x.0.path(id('A'), Hex(2, 0)).len(), 4);
    x.walks('A', 1, 0);
    assert_eq!(x.hp('A'), 30 - THORN);
    // Deep water: out of the fight for a turn.
    let mut x = field("Wb~", "Wbs");
    x.0.units.push(Figure { hp: 30, ..Figure::of_beast(&Beast::new(4, Body::Shell), Role::Plain, Hex(7, 4)) });
    x.u('b').burning = true;
    let ev = x.does('W', Skill::Hammer, 'b');
    assert!(ev.contains(&Event::Skips(id('b'))));
    assert!(!x.u('b').burning && !x.u('b').wet);
    let at = x.u('b').at;
    assert!(x.0.board.tile(at).stands());
    // A pit takes a beast for good, and puts a person on the Edge.
    let mut x = field("Wbo....s", "Wbs");
    x.does('W', Skill::Hammer, 'b');
    assert!(!x.u('b').up);
    let mut x = field("oAb....s", "bAs");
    x.step('b');
    assert_eq!((x.hp('A'), x.u('A').up), (0, true));
    // Whoever flies doesn't mind.
    let mut x = field("Wn^", "Wn");
    x.b('n').gift = Some(Gift::Wings);
    x.does('W', Skill::Hammer, 'n');
    assert_eq!((x.at('n'), x.hp('n')), ((1, 0), 26));
    // Fire on the ground catches whoever steps in.
    let mut x = field("A......s", "AAs");
    x.0.light(&[Hex(1, 0)], 2);
    x.walks('A', 1, 0);
    assert_eq!(x.hp('A'), 30 - BURN);
    // On the Edge about one blow in four is the last.
    let dead = (0..800).filter(|&k| { let mut x = field("..As...W", "sAW"); x.p('A').good = Quirk::Hums; (x.u('A').hp, x.0.luck) = (0, Luck::Real); x.0.reseed(k); x.step('s'); !x.u('A').up }).count();
    assert!((160..250).contains(&dead), "{dead} of 800");
    // Two in three run at half their HP, the others change. Old ones never run.
    let half = |age: i32| { let mut n = (0, 0); for k in 0..600 { let mut x = field("A..b", "Ab"); (x.u('b').hp, x.b('b').age, x.0.luck) = (16, age, Luck::Real); x.0.reseed(k); x.does('A', Skill::Shoot, 'b'); n.0 += x.u('b').runs.is_some() as i32; n.1 += x.b('b').wild.is_some() as i32 } n };
    let (runs, changes) = half(0);
    assert!((360..440).contains(&runs) && runs + changes == 600);
    assert_eq!(half(OLD), (0, 600));
}

mod parts {
    use super::*;
    use {Body::*, Place::*};

    #[test]
    fn fox() {
        // Ears: the first hit only.
        let mut x = field("W.b", "WWb");
        x.wear('W', Fox, Head);
        assert_eq!(x.0.odds(id('W'), id('b')), 100);
        x.does('W', Skill::HammerThrow, 'b');
        assert_eq!(x.hp('b'), 30 - 6);
        assert_eq!(x.0.odds(id('W'), id('b')), CRITICAL);
        // Eyes: below half.
        let mut x = field("W.b", "Wb");
        x.wear('W', Fox, Eyes).u('W').hp = 14;
        x.does('W', Skill::HammerThrow, 'b');
        assert_eq!(x.hp('b'), 30 - 6);
        // Mane.
        let mut x = field("Wb.....s", "Wbs");
        x.wear('W', Fox, Back);
        (x.u('b').hp, x.u('W').hp, x.u('W').fear) = (1, 20, 5);
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.hp('W'), x.u('W').fear), (21, 3), "a kill alone is 1");
        // Claw: a second whole turn, once.
        let mut x = field("Wb.s...b", "Wbs");
        x.wear('W', Fox, Arm).u('b').hp = 1;
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.0.next(), Next::You(id('W')));
        x.walks('W', 0, 1);
        assert_ne!(x.0.next(), Next::You(id('W')));
        // Paws: walk only, and everything is ready.
        let mut x = field("Wb.....s", "Wbs");
        x.wear('W', Fox, Leg);
        (x.u('b').hp, x.u('W').rest) = (1, [3; 4]);
        x.does('W', Skill::Hammer, 'b');
        assert!(x.0.again && x.u('W').rest == [0; 4]);
        // Tail: after two hexes.
        let burns = |row: &str| { let mut x = field(row, "Wb"); x.wear('W', Fox, Tail).u('W').steps = 3; x.0.act(Act::Do(Hex(3, 0), Some((0, Hex(4, 0))))).unwrap(); x.u('b').burning };
        assert_eq!((burns(".W..b"), burns("..W.b")), (true, false));
    }
    #[test]
    fn shell() {
        // Cap: only the first.
        let mut x = field(".As.....", "sAsA");
        x.wear('A', Shell, Head).wants('s', 'A').step('s');
        assert_eq!(x.hp('A'), 29);
        x.walks('A', 1, 0);
        x.step('s');
        assert_eq!(x.hp('A'), 26);
        // Eyes: after one hex at most.
        for (to, much) in [(1, 6), (3, 4)] {
            let mut x = field("A....b", "Ab");
            x.wear('A', Shell, Eyes).u('A').steps = 4;
            x.0.act(Act::Do(Hex(to, 0), Some((0, Hex(5, 0))))).unwrap();
            assert_eq!(x.hp('b'), 30 - much);
        }
        // Plate: half, after one hex at most.
        for (still, left) in [(true, 28), (false, 27)] {
            let mut x = field(".As", "sA");
            x.wear('A', Shell, Back).u('A').still = still;
            x.step('s');
            assert_eq!(x.hp('A'), left);
            // And whoever is beside the plate.
            let mut x = field("WAs", "sAW");
            x.wear('W', Shell, Back).wants('s', 'A').u('W').still = still;
            x.step('s');
            assert_eq!(x.hp('A'), left);
        }
        // Fist and Club: back at whoever bites, and at everybody beside.
        let mut x = field(".Asb", "sAb");
        x.wear('A', Shell, Arm).step('s');
        assert_eq!((x.hp('A'), x.hp('s')), (27, 28));
        let mut x = field("..s ..Ab", "sAb");
        x.wear('A', Shell, Tail).step('s');
        assert_eq!((x.hp('A'), x.hp('s'), x.hp('b')), (27, 28, 28));
        // Feet.
        let mut x = field("..Ab", "bA");
        x.b('b').gift = Some(Gift::Tusks);
        x.wear('A', Shell, Leg).step('b');
        assert_eq!(x.at('A'), (2, 0));
    }
    #[test]
    fn moth() {
        // Feelers: the hit after a friend's.
        let mut x = field(".As.Wb", "sbAW");
        x.wear('W', Moth, Head).wants('s', 'A').wants('b', 'W').step('s');
        x.step('b');
        assert_eq!((x.hp('A'), x.hp('W')), (27, 28));
        // Eyes.
        let mut x = field("W.b", "Wb");
        x.wear('W', Moth, Eyes).wear('W', Fox, Head).does('W', Skill::HammerThrow, 'b');
        assert!(x.0.next() == Next::You(id('W')) || x.u('b').asleep);
        // Wings: over a wall of rock.
        let mut p = *field("A.b", "A").p('A');
        let steps = Figure::of_person(&p, Hex(0, 0)).steps;
        p.parts[Back as usize] = Some(Moth);
        let f = Figure::of_person(&p, Hex(0, 0));
        assert!(f.steps == steps + 1 && f.flies());
        // Hand: half of the next bite.
        let mut x = field(".W.b", "WbW");
        x.wear('W', Moth, Arm).wants('b', 'W').does('W', Skill::HammerThrow, 'b');
        assert_eq!(x.0.intent(id('b')).unwrap().most, 2);
        x.step('b');
        assert_eq!((x.hp('W'), x.u('b').weak), (28, false));
        // Feet: away from whoever hit.
        let mut x = field("..As", "sA");
        x.wear('A', Moth, Leg).step('s');
        assert!(x.u('A').at.dist(Hex(3, 0)) == 2 && x.hp('A') == 27);
        // Tail.
        let mut x = field("W.b", "Wb");
        x.wear('W', Moth, Tail).u('b').pinned = true;
        x.does('W', Skill::HammerThrow, 'b');
        assert_eq!(x.hp('b'), 30 - 9);
    }
    #[test]
    fn boar() {
        // Tusks: 1 more than nothing.
        let mut x = field("A..b", "Ab");
        x.wear('A', Boar, Head).does('A', Skill::Shoot, 'b');
        assert_eq!(x.at('b'), (4, 0));
        // Eyes: whoever hurt last.
        let mut x = field(".Ws.b", "sWb");
        x.wear('W', Boar, Eyes).step('s');
        x.does('W', Skill::HammerThrow, 'b');
        assert_eq!(x.hp('b'), 27);
        let mut x = field(".Wfs", "fWs");
        x.wear('W', Boar, Eyes).step('f');
        x.does('W', Skill::Hammer, 'f');
        assert_eq!(x.hp('f'), 30 - 8 - SLAM);
        // Bristles.
        let mut x = field(".As", "sA");
        x.wear('A', Boar, Back).step('s');
        assert_eq!(x.at('s'), (4, 0));
        // Fist, for a push and for a pull.
        let mut x = field(".Wb", "Wb");
        x.wear('W', Boar, Arm).does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 30 - 4 - 5);
        let mut x = field("W..b", "Wb");
        x.wear('W', Boar, Arm).does('W', Skill::Drag, 'b');
        assert_eq!(x.hp('b'), 30 - 3 - 5);
        // Hooves: after two hexes in a line.
        let mut x = field("W..b....", "Wb");
        x.wear('W', Boar, Leg).u('W').steps = 3;
        x.0.act(Act::Do(Hex(2, 0), Some((0, Hex(3, 0))))).unwrap();
        assert_eq!((x.at('b'), x.hp('b')), ((6, 0), 24));
        // Tail: first next round, and 4 harder.
        let mut x = field("Wb.....s", "Wbs");
        x.wear('W', Boar, Tail).does('W', Skill::Hammer, 'b');
        while x.0.round == 1 { x.0.step(); }
        assert_eq!(x.0.queue[0].id, id('W'));
        let b = x.no('b');
        x.u('b').at = Hex(x.0.units[x.no('W')].at.0 + 1, x.0.units[x.no('W')].at.1);
        let hp = x.0.units[b].hp;
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(hp - x.hp('b'), 8);
    }
    #[test]
    fn toad() {
        // Mouth.
        let mut x = field("A...b", "Ab");
        x.wear('A', Toad, Head).does('A', Skill::Shoot, 'b');
        assert_eq!(x.at('b'), (3, 0));
        // Eyes.
        let mut x = field("A...b", "Ab");
        x.wear('A', Toad, Eyes).u('b').poison = 2;
        assert_eq!(x.0.odds(id('A'), id('b')), 100);
        // Glands.
        let mut x = field(".As", "sA");
        x.wear('A', Toad, Back).step('s');
        assert_eq!(x.u('s').poison, 1);
        // Tongue, for a push and for a pull.
        for (row, s) in [("Wb..", Skill::Hammer), ("W..b", Skill::Drag)] {
            let mut x = field(row, "WWb");
            x.wear('W', Toad, Arm).does('W', s, 'b');
            assert_eq!(x.u('b').poison, VENOM + 1);
        }
        // Legs and Tail: when poison hurts a beast.
        let mut x = field("W.b", "Wb");
        x.wear('W', Toad, Leg).wear('W', Toad, Tail);
        (x.u('W').hp, x.u('W').rest, x.u('b').poison) = (20, [0, 3, 3, 3], 2);
        x.walks('W', 0, 0);
        assert_eq!((x.hp('W'), x.u('W').rest), (22, [0, 0, 0, 0]));
    }
    #[test]
    fn newt() {
        // Crest.
        let mut x = field("A..b", "AAb");
        x.wear('A', Newt, Head).does('A', Skill::Shoot, 'b');
        assert!(x.u('b').burning && x.0.fire[3] == 0);
        // Eyes.
        let mut x = field("A..b", "AAb");
        x.wear('A', Newt, Eyes).u('b').burning = true;
        x.does('A', Skill::RopeArrow, 'b');
        assert_eq!(x.hp('b'), 30 - 6);
        let b = x.no('b');
        x.0.kindle(b);
        assert_eq!(x.u('b').embers, 3);
        // Scales.
        let mut x = field("A..b", "A");
        x.wear('A', Newt, Back).u('A').hp = 20;
        let i = x.no('A');
        x.0.hurt(i, BURN, Some(Way::Fire), None, false, false);
        assert_eq!(x.hp('A'), 20);
        // Hand: a burning one bursts, whoever killed it.
        let mut x = field("A..bs..H", "AAsH");
        x.wear('H', Newt, Arm);
        (x.u('b').hp, x.u('b').burning) = (1, true);
        x.does('A', Skill::Shoot, 'b');
        assert_eq!((x.hp('s'), x.u('s').burning), (30 - 2 * BURST, true));
        // Feet: whoever one walks past.
        let mut x = field("A...... .s.....b", "AAsb");
        x.wear('A', Newt, Leg).u('A').steps = 3;
        x.walks('A', 3, 0);
        assert!(x.u('s').burning && x.hp('s') == 27 && !x.u('b').burning);
        // Tail: once.
        let mut x = field(".As....W", "sAsA");
        x.wear('A', Newt, Tail).u('A').hp = 0;
        for _ in 0..40 { if !x.u('A').up || x.p('A').parts[Tail as usize].is_none() { break } x.0.luck = Luck::Real; let (a, s) = (x.no('A'), x.no('s')); x.0.strike(s, a, 3, 3, Way::Blow); }
        assert!(x.u('A').up && x.p('A').parts[Tail as usize].is_none());
    }
}
