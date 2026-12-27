//! Every skill, trick, part, quirk, nature, wild thing, gift and ground in a small fight of its own. And every ruse, played turn by turn.
use super::*;

/// A field of a few letters: A, W and H are an archer, a warden and a witch, f s m b t n young beasts of each body, # rock, ~ water, ^ thorns, * ice, o a pit.
/// Everybody has 30 HP, people hit for 4 and beasts for 3, nothing is critical by chance and nobody runs. The left edge of the field hurts whoever is pushed against it.
struct Field(Fight);
const LETTERS: &str = "AWHfsmbtn";
/// Rows from the top, parted by spaces, and who acts in which order this round.
fn field(rows: &str, order: &str) -> Field {
    let mut f = Fight {
        fire: vec![0; CELLS], board: Board { tiles: vec![Tile::Ground; CELLS], start: Hex(0, 2), shape: 0, place: 0, view: 0 }, units: vec![], round: 1, queue: vec![], stakes: 0, lost: false, again: false,
        more: false, seen: 0, gentle: false, over: None, ruses: vec![], last: None, dice: Dice(7), luck: Luck::Set(0), ev: vec![], slain: vec![],
    };
    for (y, row) in rows.split(' ').enumerate() {
        for (x, c) in row.chars().enumerate() {
            let at = Hex(x as i32, y as i32);
            f.board.tiles[at.idx()] = match c { '#' => Tile::Rock, '~' => Tile::Water, '^' => Tile::Thorn, '*' => Tile::Ice, 'o' => Tile::Pit, _ => Tile::Ground };
            let Some(k) = LETTERS.find(c) else { continue };
            let u = if k < 3 {
                let class = CLASSES[k];
                let s = class.skills();
                let p = Person { id: FOLK + k as u32, name: k as u8, class, look: 0, nature: Nature::Brave, mark: Some(Quirk::LuckyCoin), flaw: Quirk::SweetTooth, skills: [Some(s[0]), Some(s[1]), Some(s[2]), None], parts: [None; 6], hp: 30, fear: 0, broken: false, wound: None, dead: false, trips: 0, kills: 0, ruses: [0; 12], nick: None };
                Figure { max: 30, lo: 4, hi: 4, ..Figure::of_person(&p, at) }
            } else {
                Figure { max: 30, hp: 30, lo: 3, hi: 3, ..Figure::of_beast(&Beast::new(k as u32, BODIES[k - 3]), Role::Plain, at) }
            };
            f.units.push(u);
        }
    }
    // Yours act before theirs. Whoever of yours comes after one of theirs acts in the next round.
    let end = order.chars().zip(order.chars().skip(1)).position(|(a, b)| id(a) < FOLK && id(b) > FOLK - 1).map_or(order.len(), |k| k + 1);
    f.queue = order[..end].chars().map(|c| Slot { id: id(c), second: false }).collect();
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
        self.p(c).skills[1] = Some(s);
        self.u(c).rest[1] = 0;
        let at = self.u(c).at;
        self.0.act(Act::Do(at, Some((1, h))))
    }
    fn does(&mut self, c: char, s: Skill, t: char) -> Vec<Event> {
        let h = self.u(t).at;
        self.on(c, s, h).unwrap()
    }
    fn walks(&mut self, c: char, x: i32, y: i32) -> Vec<Event> {
        assert!(self.0.pick(id(c)));
        self.0.act(Act::Do(Hex(x, y), None)).unwrap()
    }
    /// The beast whose turn it is does what it wants.
    fn step(&mut self, c: char) -> Vec<Event> {
        assert_eq!(self.0.next(), Next::Other(id(c)));
        self.0.step()
    }
    /// Everybody of theirs has their turn.
    fn theirs(&mut self) -> Vec<Event> {
        let (mut all, round) = (vec![], self.0.round);
        while self.0.round == round && let Next::Other(_) = self.0.next() { all.extend(self.0.step()) }
        all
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
        // Shoot: 2 to 5 hexes, not a neighbour.
        let mut x = field("A.f....s", "Afs");
        assert!(x.on('A', Skill::Shoot, Hex(7, 0)).is_err());
        x.does('A', Skill::Shoot, 'f');
        assert_eq!(x.hp('f'), 28, "4 halved, a fox is swift");
        let mut x = field("Ab", "Ab");
        assert!(x.on('A', Skill::Shoot, Hex(1, 0)).is_err());
        // Pin: it stands where it stood after its next turn, and walks again after that.
        let mut x = field(".A..b", "Ab");
        x.wants('b', 'A').does('A', Skill::Pin, 'b');
        x.step('b');
        assert_eq!((x.hp('b'), x.at('b'), x.hp('A')), (27, (4, 0), 30));
        x.walks('A', 1, 0);
        x.step('b');
        assert_eq!(x.hp('A'), 27);
        // Watch: shot where it comes near, and its turn is over. Only the first.
        let mut x = field("A......b .......s", "Abs");
        x.on('A', Skill::Watch, Hex(0, 0)).unwrap();
        x.step('b');
        assert_eq!((x.hp('b'), x.at('b').0 >= 4, x.u('A').watch), (30 - 15, true, false));
        x.step('s');
        assert_eq!(x.hp('s'), 30);
        // It lost one turn, not two.
        x.walks('A', 0, 0);
        assert!(x.step('b').iter().any(|e| matches!(e, Event::Walk(..))));
        // A swift one is shot and comes all the same.
        let mut x = field("A....f", "Af");
        x.b('f').age = 1;
        x.on('A', Skill::Watch, Hex(0, 0)).unwrap();
        x.step('f');
        assert_eq!((x.hp('f'), x.hp('A')), (30 - 8, 26));
        // Volley: it and whoever is beside it.
        let mut x = field("A..bs..n", "Absn");
        x.does('A', Skill::Volley, 'b');
        assert_eq!((x.hp('b'), x.hp('s'), x.hp('n')), (25, 25, 30));
        // Fire Arrow: it burns once, when its turn begins.
        let mut x = field("A..b", "Ab");
        x.does('A', Skill::FireArrow, 'b');
        assert_eq!((x.hp('b'), x.u('b').burning), (30 - 4 - SLAM, false));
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
        // Heave: over the shoulder, and hurt.
        let mut x = field("..Wb", "Wb");
        x.does('W', Skill::Heave, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((0, 0), 30 - FIST));
        // A friend isn't hurt.
        let mut x = field("..WA", "Wb");
        x.0.units.push(Figure { hp: 30, ..Figure::of_beast(&Beast::new(6, Body::Boar), Role::Plain, Hex(7, 4)) });
        x.does('W', Skill::Heave, 'A');
        assert_eq!((x.at('A'), x.hp('A')), ((0, 0), 30));
        // Roar beats every other wish.
        let mut x = field("........ ........ .WsA", "Ws");
        x.wants('s', 'A').on('W', Skill::Roar, Hex(1, 2)).unwrap();
        assert!(matches!(&x.0.signs()[0].does, Does::Hits { on, most: 2, .. } if *on == id('W')));
        x.step('s');
        assert_eq!((x.hp('A'), x.hp('W')), (30, 28));
        // Stomp: everybody beside him, and away with them.
        let mut x = field(".bWs", "Wbs");
        x.on('W', Skill::Stomp, Hex(2, 0)).unwrap();
        assert_eq!((x.hp('b'), x.hp('s'), x.at('b'), x.at('s')), (26, 28, (0, 0), (4, 0)));
        // Brace: half, and firm.
        let mut x = field("W.b", "Wb");
        x.wants('b', 'W').on('W', Skill::Brace, Hex(0, 0)).unwrap();
        x.step('b');
        assert_eq!((x.hp('W'), x.at('W')), (28, (0, 0)));
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 23, "3 harder");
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
        assert_eq!(x.0.odds(id('H'), id('b')), 100);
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
        // Hex: poison, and 2 more from every hit.
        let mut x = field("H..b.... W", "HHb");
        x.does('H', Skill::Hex, 'b');
        x.does('H', Skill::Moonfire, 'b');
        assert_eq!(x.hp('b'), 30 - 6 - VENOM - 1);
    }
}

#[test]
fn tricks() {
    // Pounce: 6 hexes over anything, and 1 harder.
    let mut x = field(".A..#f", "fA");
    x.b('f').age = 1;
    x.wants('f', 'A');
    assert!(matches!(x.0.signs()[0].does, Does::Hits { deed: Deed::Trick(Trick::Pounce), most: 4, .. }));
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
    let mut x = field(".A....t", "tA");
    x.b('t').age = 1;
    x.wants('t', 'A').step('t');
    assert_eq!(x.hp('A'), 30 - 3 - VENOM);
    let (a, t) = (x.u('A').at, x.u('t').at);
    assert_eq!(a.dist(t), 1);
    // Blaze: three hexes burn, people and all.
    let mut x = field(".AW.n", "nAW");
    x.b('n').age = 1;
    x.wants('n', 'W').step('n');
    assert_eq!((x.hp('A'), x.hp('W')), (27 - SCRAPE, 27 - SCRAPE));
    // A trick rests for two turns after it, and the sign knows.
    let mut x = field(".A..m", "mA");
    x.b('m').age = 1;
    x.wants('m', 'A').step('m');
    for deed in [Deed::Bite, Deed::Bite, Deed::Trick(Trick::Dust)] {
        assert!(matches!(x.0.signs()[0].does, Does::Hits { deed: d, .. } if d == deed));
        // Whoever was put to sleep has no turn in between.
        if x.0.hands().contains(&id('A')) { x.walks('A', 1, 0); }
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
    x.does('A', Skill::Frost, 's');
    assert_eq!(x.hp('s'), 30 - 6);
    // Moonmad: whoever is nearest, a friend too.
    let mut x = field(".A.sb", "sAb");
    x.b('s').wild = Some(Moonmad);
    x.wants('s', 'A').step('s');
    assert_eq!((x.hp('A'), x.hp('b')), (30, 30 - 5));
    // Giant and Moonmad in numbers.
    let (plain, of) = (Figure::of_beast(&Beast::new(1, Body::Boar), Role::Plain, Hex(0, 0)), |w| Figure::of_beast(&Beast { wild: Some(w), ..Beast::new(1, Body::Boar) }, Role::Plain, Hex(0, 0)));
    let g = of(Giant);
    assert_eq!((g.max, g.lo, g.hi, g.steps), (plain.max + 8, plain.lo + 1, plain.hi + 1, plain.steps - 1));
    assert_eq!((of(Moonmad).lo, of(Moonmad).hi), (plain.lo + 2, plain.hi + 2));
    // Swollen: 4 to everybody beside it.
    let mut x = field(".AbsW", "AbsW");
    (x.b('b').wild, x.u('b').hp) = (Some(Swollen), 1);
    x.does('A', Skill::Hammer, 'b');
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
    for (g, s, much) in [(Gift::Swift, Skill::Shoot, 2), (Gift::Shell, Skill::Hammer, 2), (Gift::Ember, Skill::Moonfire, 2), (Gift::Venom, Skill::Shoot, 4)] {
        let c = ['A', 'W', 'H'][s.class() as usize];
        let mut x = field(&if c == 'W' { "Wb".into() } else { format!("{c}.b") }, &format!("{c}b"));
        x.b('b').gift = Some(g);
        x.does(c, s, 'b');
        assert_eq!(x.hp('b'), 30 - much, "{g:?}");
    }
    // What a bite leaves behind.
    let bitten = |g: Gift| { let mut x = field("....As", "sAs"); x.b('s').gift = Some(g); x.step('s'); x };
    assert_eq!(bitten(Gift::Venom).u('A').poison, VENOM - 1);
    assert_eq!(bitten(Gift::Ember).hp('A'), 27 - SCRAPE);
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
    let broken = |n: Nature| { let mut x = field("...AW..s", "AWs"); x.p('A').nature = n; (x.u('A').broken, x.u('W').hp) = (true, 20); let i = x.no('A'); x.0.nature(i); let ev = std::mem::take(&mut x.0.ev); (x, ev) };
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
    let with = |q: Quirk| { let mut x = field("Wb", "Wb"); x.p('W').mark = Some(q); x };
    assert_eq!(with(BigHands).0.odds(id('W'), id('b')), CRITICAL);
    // Big Hands.
    let mut x = with(BigHands);
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.at('b'), (3, 0));
    // A grudge against whoever got away, a poacher's hand for whoever runs.
    let mut x = with(Grudge);
    x.b('b').away = 1;
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 22);
    let mut x = with(Poacher);
    x.u('b').runs = Some(1);
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 22);
    // The Other Half, while a friend is down.
    let mut x = field("Wb.....A", "Wb");
    (x.p('W').mark, x.u('A').hp) = (Some(OtherHalf), 0);
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 23);
    // Lucky Coin: the first blow on the Edge never kills.
    for k in 0..200 {
        let mut x = field("..As", "sA");
        (x.u('A').hp, x.0.luck) = (0, Luck::Real);
        x.0.reseed(k);
        assert!(x.step('s').contains(&Event::Coin(id('A'), true)));
    }
    // Hums: friends beside them.
    let mut x = field("WA.....s", "Ws");
    (x.p('W').mark, x.u('A').fear) = (Some(Hums), 5);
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
    assert_eq!((of(OldWound).0, of(WeakLungs).1.steps), (hp - 4, plain.steps - 1));
}
#[test]
fn ground() {
    // Pushed against rock, the edge, somebody else.
    let mut x = field("Wb#", "Wb");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 26 - SLAM);
    let mut x = field("Wbs", "Wbs");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!((x.hp('b'), x.hp('s'), x.at('s')), (26 - SLAM, 30 - SLAM, (3, 0)), "and pushed on");
    // Thorns, walked into and pushed into. Nobody walks through them who can go round.
    let mut x = field("Wb^", "Wb");
    x.does('W', Skill::Hammer, 'b');
    assert_eq!(x.hp('b'), 26 - SLAM);
    let mut x = field("A^......", "A");
    assert_eq!(x.0.path(id('A'), Hex(2, 0)).len(), 4);
    x.walks('A', 1, 0);
    assert_eq!(x.hp('A'), 30 - SCRAPE);
    // Deep water: out of the fight for two turns.
    let mut x = field("Wb~", "Wbs");
    x.0.units.push(Figure { hp: 30, ..Figure::of_beast(&Beast::new(4, Body::Shell), Role::Plain, Hex(7, 4)) });
    x.u('b').burning = true;
    let ev = x.does('W', Skill::Hammer, 'b');
    assert!(ev.contains(&Event::Skips(id('b'))));
    assert!(!x.u('b').burning && x.u('b').wet && x.hp('b') == 30 - 4 - SLAM);
    x.theirs();
    x.walks('W', 0, 0);
    assert!(!x.u('b').wet);
    let at = x.u('b').at;
    assert!(x.0.board.tile(at).stands());
    // A pit takes a beast for good, and puts a person on the Edge. The sign says so before.
    let mut x = field("oWb", "Wb");
    x.walks('W', 1, 0);
    assert_eq!(x.0.signs()[0].pit, Some(id('W')));
    x.theirs();
    assert_eq!(x.hp('W'), 0);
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
    let mut x = field("A......s", "As");
    x.0.light(&[Hex(1, 0)], 2);
    x.walks('A', 1, 0);
    x.step('s');
    assert_eq!(x.hp('A'), 30 - SCRAPE);
    // On the Edge about one blow in four is the last.
    let dead = (0..800).filter(|&k| { let mut x = field("..As.......W", "sAW"); x.p('A').mark = None; (x.u('A').hp, x.0.luck) = (0, Luck::Real); x.0.reseed(k); x.step('s'); !x.u('A').up }).count();
    assert!((160..250).contains(&dead), "{dead} of 800");
    // Two in three run at half their HP, the others change. Old ones never run.
    let half = |age: i32| { let mut n = (0, 0); for k in 0..600 { let mut x = field("A..b", "Ab"); (x.u('b').hp, x.b('b').age, x.0.luck) = (16, age, Luck::Real); x.0.reseed(k); x.does('A', Skill::Shoot, 'b'); n.0 += x.u('b').runs.is_some() as i32; n.1 += x.b('b').wild.is_some() as i32 } n };
    let (runs, changes) = half(0);
    assert!((360..440).contains(&runs) && runs + changes == 600);
    assert_eq!(half(OLD), (0, 600));
}

/// A won fight is over when every beast that is left goes with its next turn and nobody can get to one before.
#[test]
fn nobody_waits_for_runners() {
    let ends = |rows: &str, set: &dyn Fn(&mut Field)| {
        let mut x = field(rows, "AWb");
        x.u('b').runs = Some(0);
        x.0.luck = Luck::Real;
        set(&mut x);
        let ev = x.walks('A', 0, 2);
        assert_eq!(ev.contains(&Event::Gone(id('b'))), x.0.over == Some(true));
        x.u('b').away && !x.u('b').up
    };
    assert!(ends("W..........b ............ A", &|_| {}));
    assert!(!ends("........W..b ............ A", &|_| {}), "he can hit it");
    assert!(!ends("W..........b ............ A", &|x| x.u('b').pinned = true), "it has to stay");
    assert!(!ends("W..........b ............ A", &|x| x.u('b').runs = Some(1)), "it only began to run");
    assert!(!ends("W.........b. ............ A", &|_| {}), "it has a way to go");
    assert!(!ends("W..........b ............ A", &|x| { x.0.units.push(Figure { hp: 30, ..Figure::of_beast(&Beast::new(4, Body::Shell), Role::Plain, Hex(7, 4)) }) }), "somebody else is still here");
}
/// And nobody loses a kill by it: whenever it would end, no order and no two orders of whoever can still act do anything to a beast.
#[test]
fn slow_no_kill_is_lost() {
    fn touch(f: &Fight, deep: bool) -> bool {
        let left = |f: &Fight| f.units.iter().filter(|u| !u.man()).map(|u| (u.hp, u.at, u.up, u.held())).collect::<Vec<_>>();
        f.hands().into_iter().any(|id| {
            let mut g = f.clone();
            g.pick(id);
            let (map, i) = (g.reach(id), g.no(id).unwrap());
            Hex::all().filter(|h| map[h.idx()].is_some()).any(|h| {
                let does = (0..4).flat_map(|k| Hex::all().map(move |at| (k, at))).filter(|&(k, at)| g.can(i, k, h, at)).map(Some);
                std::iter::once(None).chain(does).filter_map(|s| g.after(Act::Do(h, s), 3)).any(|x| left(&x) != left(f) || deep && touch(&x, false))
            })
        })
    }
    let (mut all, mut ended) = (0, 0);
    for seed in 0..60 {
        crate::bot::CAREFUL.expedition(&mut Run::new(seed), &mut Dice(seed), |r, ev| {
            let Some(f) = r.fight().filter(|f| ev.is_empty() && matches!(f.next(), Next::You(_))) else { return };
            if f.side(false).iter().any(|&i| !f.goes(f.units[i].id)) { return }
            // As it is when one of them has acted already, or two.
            let hands = f.hands();
            for few in 1..1 << hands.len() {
                let mut g = f.clone();
                g.queue.retain(|s| hands.iter().position(|&h| h == s.id).is_none_or(|k| few >> k & 1 == 1));
                all += 1;
                if g.idle() { ended += 1; assert!(!touch(&g, true), "seed {seed}") }
            }
        });
    }
    assert!(all > 100 && ended > 10, "{ended} of {all}");
}

mod parts {
    use super::*;
    use {Body::*, Place::*};

    #[test]
    fn fox() {
        // Ears: the first hit only.
        let mut x = field("Wb", "WWb");
        x.wear('W', Fox, Head);
        assert_eq!(x.0.odds(id('W'), id('b')), 100);
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 30 - 12);
        assert_eq!(x.0.odds(id('W'), id('b')), CRITICAL);
        // Eyes: below half.
        let mut x = field("Wb", "Wb");
        x.wear('W', Fox, Eyes).u('W').hp = 14;
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 30 - 7);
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
        let burns = |row: &str| { let mut x = field(row, "Wb"); x.wear('W', Fox, Tail).u('W').steps = 3; x.0.act(Act::Do(Hex(3, 0), Some((0, Hex(4, 0))))).unwrap(); x.hp('b') < 30 - 6 };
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
        let mut x = field("Wb", "Wb");
        x.wear('W', Moth, Eyes).wear('W', Fox, Head).does('W', Skill::Hammer, 'b');
        assert!(x.0.next() == Next::You(id('W')) || x.u('b').asleep);
        // Wings: over a wall of rock.
        let mut p = *field("A.b", "A").p('A');
        let steps = Figure::of_person(&p, Hex(0, 0)).steps;
        p.parts[Back as usize] = Some(Moth);
        let f = Figure::of_person(&p, Hex(0, 0));
        assert!(f.steps == steps + 1 && f.flies());
        // Hand: half of the next bite.
        let mut x = field(".Wb", "Wb");
        x.wear('W', Moth, Arm).wants('b', 'W').does('W', Skill::Hammer, 'b');
        assert!(matches!(x.0.signs()[0].does, Does::Hits { most: 2, .. }));
        x.step('b');
        assert_eq!((x.hp('W'), x.u('b').weak), (28, false));
        // Feet: away from whoever hit.
        let mut x = field("..As", "sA");
        x.wear('A', Moth, Leg).step('s');
        assert!(x.u('A').at.dist(Hex(3, 0)) == 2 && x.hp('A') == 27);
        // Tail.
        let mut x = field("Wb", "Wb");
        x.wear('W', Moth, Tail).u('b').pinned = true;
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 30 - 16);
    }
    #[test]
    fn boar() {
        // Tusks: 1 more than nothing.
        let mut x = field("A..b", "Ab");
        x.wear('A', Boar, Head).does('A', Skill::Shoot, 'b');
        assert_eq!(x.at('b'), (4, 0));
        // Eyes: whoever hurt last.
        let mut x = field(".sWb", "s");
        x.wear('W', Boar, Eyes).step('s');
        x.does('W', Skill::Hammer, 'b');
        assert_eq!(x.hp('b'), 26);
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
        assert_eq!(x.hp('b'), 30 - 4 - FIST);
        let mut x = field("W..b", "Wb");
        x.wear('W', Boar, Arm).does('W', Skill::Drag, 'b');
        assert_eq!(x.hp('b'), 30 - 3 - FIST);
        // Hooves: after two hexes in a line.
        let mut x = field("W..b....", "Wb");
        x.wear('W', Boar, Leg).u('W').steps = 3;
        x.0.act(Act::Do(Hex(2, 0), Some((0, Hex(3, 0))))).unwrap();
        assert_eq!((x.at('b'), x.hp('b')), ((6, 0), 24));
        // Tail: 4 harder next round.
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
        assert_eq!(x.u('b').embers, 2);
        // Scales.
        let mut x = field("A..b", "A");
        x.wear('A', Newt, Back).u('A').hp = 20;
        let i = x.no('A');
        x.0.hurt(i, SCRAPE, Some(Way::Fire), None, false, false);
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
        assert!(x.u('s').burning && !x.u('b').burning);
        // Tail: once.
        let mut x = field(".As....W", "sAsA");
        x.wear('A', Newt, Tail).u('A').hp = 0;
        for _ in 0..40 { if !x.u('A').up || x.p('A').parts[Tail as usize].is_none() { break } x.0.luck = Luck::Real; let (a, s) = (x.no('A'), x.no('s')); x.0.strike(s, a, 3, 3, Way::Blow); }
        assert!(x.u('A').up && x.p('A').parts[Tail as usize].is_none());
    }
}

/// Every ruse as it is played: round by round, all by orders you can give and signs you can see.
mod ruses {
    use super::*;
    impl Field {
        /// Whether this has happened, and who did it.
        fn named(&self, r: Ruse) -> Option<char> {
            self.0.ruses.iter().find(|x| x.0 == r).map(|x| LETTERS.chars().find(|&c| id(c) == x.1).unwrap())
        }
        /// What the sign over a beast says: its deed, and who is hit.
        fn sign(&self, c: char) -> (Deed, String) {
            let s = self.0.signs().into_iter().find(|s| s.id == id(c)).unwrap();
            let Does::Hits { hits, deed, .. } = s.does else { panic!("{c}: {:?}", s.does) };
            (deed, hits.iter().map(|&h| LETTERS.chars().find(|&c| id(c) == h).unwrap()).collect())
        }
        fn grown(&mut self, c: char) -> &mut Self {
            self.b(c).age = 1;
            self
        }
    }
    #[test]
    fn landslide() {
        // The one that wants you comes and stands between you and the pit. Then one blow, whatever HP it has.
        let mut x = field("W.o..b #.......", "Wb");
        for _ in 0..2 { x.walks('W', 0, 0); x.step('b'); }
        assert_eq!(x.at('b'), (1, 0));
        x.does('W', Skill::Hammer, 'b');
        assert!(!x.u('b').up);
        assert_eq!((x.named(Ruse::Landslide), x.0.over), (Some('W'), Some(true)));
        // Winged: not that way. But whoever is pinned can't fly.
        let mut x = field("Wbo....A", "AWb");
        x.b('b').gift = Some(Gift::Wings);
        let mut y = Field(x.0.clone());
        x.0.pick(id('W'));
        x.does('W', Skill::Hammer, 'b');
        assert!(x.u('b').up && x.named(Ruse::Landslide).is_none());
        y.p('A').skills[1] = Some(Skill::Pin);
        y.u('b').pinned = true;
        y.0.pick(id('W'));
        y.does('W', Skill::Hammer, 'b');
        assert!(!y.u('b').up);
    }
    #[test]
    fn goad() {
        // A Charge hits the first body on its line. You stand so that it is one of its own.
        let mut x = field(".A......s.b", "Asb");
        x.grown('b').wants('b', 'A');
        assert_eq!(x.sign('b').1.chars().next(), Some('s'));
        let ev = x.walks('A', 0, 0);
        assert!(!ev.is_empty());
        x.theirs();
        // Three and two harder, critical.
        assert_eq!((x.named(Ruse::Goad), x.hp('s')), (Some('A'), 30 - 15));
        // Tusked: half.
        let mut x = field(".A......s.b", "Asb");
        x.grown('b').b('s').gift = Some(Gift::Tusks);
        x.walks('A', 0, 0);
        x.theirs();
        assert_eq!(x.hp('s'), 30 - 8);
        // Told every time, not only the first.
        x.0.ev.clear();
        for _ in 0..2 { x.0.ruse(Ruse::Goad, id('A')) }
        assert_eq!(x.0.told().len(), 2);
    }
    #[test]
    fn avalanche() {
        // Bram braces beside the big one, the others come for him, and it quakes under all of them.
        let mut x = field(".Ws..... ....f...", "Wfs");
        x.grown('s').on('W', Skill::Brace, Hex(1, 0)).unwrap();
        x.theirs();
        assert_eq!(x.named(Ruse::Avalanche), Some('W'));
        // One less than it bites, critical for the Fox, half and half for him.
        assert_eq!((x.hp('f'), x.hp('W')), (30 - 6, 30 - 2 - 1));
    }
    #[test]
    fn backfire() {
        // Two stand together, so it wants one of them, and one of its own is between.
        let mut x = field("A.Ws.n ########", "AWn");
        x.grown('n');
        x.walks('A', 1, 0);
        assert_eq!(x.sign('n').0, Deed::Trick(Trick::Blaze));
        assert!(x.sign('n').1.starts_with('s'));
        x.walks('W', 2, 0);
        x.theirs();
        assert!(x.named(Ruse::Backfire).is_some() && x.u('s').burning);
        assert_eq!(x.hp('s'), 30 - 9);
    }
    #[test]
    fn lullaby() {
        // Whoever the Moth wants stands among its friends: its dust puts them to sleep, and every hit on them is critical.
        let mut x = field("A.Wsm", "AWms");
        x.grown('m').u('W').fear = 5;
        x.walks('A', 0, 0);
        x.walks('W', 2, 0);
        assert_eq!(x.sign('m'), (Deed::Trick(Trick::Dust), "Ws".into()));
        x.theirs();
        assert!(x.u('s').asleep && x.named(Ruse::Lullaby) == Some('W'));
        // Bram sleeps too, and Wren has her turn.
        assert_eq!(x.0.hands(), [id('A')]);
        x.does('A', Skill::Shoot, 's');
        assert_eq!(x.hp('s'), 30 - 12);
    }
    #[test]
    fn domino() {
        // Three in a row: one blow, eight for each, and each goes on by one.
        let mut x = field("Wbsf....", "Wb");
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.hp('b'), x.hp('s'), x.hp('f')), (30 - 4 - SLAM, 30 - SLAM, 30 - SLAM));
        assert_eq!((x.named(Ruse::Domino), x.at('f')), (Some('W'), (4, 0)));
        // Two, and the pit behind them.
        let mut x = field("Wbso....", "Wb");
        x.does('W', Skill::Hammer, 'b');
        assert!(!x.u('s').up && x.named(Ruse::Domino) == Some('W'));
    }
    #[test]
    fn pyre() {
        // Hazel burns the ground behind it, Bram hammers it in: the hit, and eight when its turn begins.
        let mut x = field("Wb...H", "HWb");
        x.on('H', Skill::Blaze, Hex(4, 0)).unwrap();
        assert!(!x.u('b').burning);
        x.does('W', Skill::Hammer, 'b');
        assert!(x.u('b').burning && x.named(Ruse::Pyre) == Some('W'));
        // With less than eight left its sign says so, and nobody has to hit it.
        let mut y = Field(x.0.clone());
        y.u('b').hp = SLAM;
        assert_eq!(y.0.signs()[0].does, Does::Falls);
        x.step('b');
        assert_eq!(x.hp('b'), 30 - 4 - SLAM);
    }
    #[test]
    fn undertow() {
        // Into the pond: two turns are lost, and whoever hits it meanwhile hits three times as hard.
        let mut x = field("Wb~..A ....H", "WAHb");
        x.does('W', Skill::Hammer, 'b');
        x.does('A', Skill::Shoot, 'b');
        assert_eq!((x.hp('b'), x.named(Ruse::Undertow)), (30 - 4 - SLAM - 12, Some('A')));
        assert_eq!(x.0.signs()[0].does, Does::Skips);
    }
    #[test]
    fn sleepwalk() {
        // Dust on the one that never came near the pit, and a friend carries it there.
        let mut x = field("H.Wbo", "HWb");
        x.does('H', Skill::Dust, 'b');
        x.does('W', Skill::Hammer, 'b');
        assert!(!x.u('b').up && x.named(Ruse::Sleepwalk) == Some('W'));
        // An Elder is never moved.
        let mut x = field("H.Wbo", "HWb");
        x.u('b').role = Role::Boss;
        x.does('H', Skill::Dust, 'b');
        assert_eq!(x.0.odds(id('W'), id('b')), 100);
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.at('b'), x.hp('b')), ((3, 0), 30 - 12));
        // A winged one wakes at the blow and flies. Whoever changes places with it doesn't wake it.
        let mut x = field("H.Wbo", "HWb");
        x.b('b').gift = Some(Gift::Wings);
        x.does('H', Skill::Dust, 'b');
        x.does('W', Skill::Hammer, 'b');
        assert!(x.u('b').up && x.named(Ruse::Sleepwalk).is_none());
    }
    #[test]
    fn sitting_duck() {
        // Pinned: the two others hit it as hard as they can, down to half of what it had, and it can't come.
        let mut x = field("A..b...W H", "AHWb");
        x.does('A', Skill::Pin, 'b');
        x.u('b').hp = 30;
        let hp = x.hp('b');
        x.does('H', Skill::Moonfire, 'b');
        assert_eq!((x.hp('b'), x.named(Ruse::SittingDuck)), (hp - 12, None));
        x.u('W').at = Hex(4, 0);
        x.does('W', Skill::Hammer, 'b');
        assert_eq!((x.hp('b'), x.named(Ruse::SittingDuck)), (hp - 12 - 12, Some('W')));
    }
    #[test]
    fn feint() {
        // The only way to Wren leads through thorns, and it wants her all the same.
        let mut x = field("A^.b #......", "Ab");
        x.walks('A', 0, 0);
        x.theirs();
        assert_eq!((x.named(Ruse::Feint), x.at('b')), (Some('A'), (1, 0)));
        // It bites, and its tusks push her against the edge.
        assert_eq!((x.hp('b'), x.hp('A')), (30 - SLAM, 30 - 3 - SCRAPE));
    }
    #[test]
    fn ambush() {
        // Wren looks at the gap. The Boar never arrives.
        let mut x = field("AW...b", "WAb");
        x.grown('b').wants('b', 'W').walks('W', 1, 0);
        assert_eq!(x.sign('b').0, Deed::Trick(Trick::Charge));
        x.on('A', Skill::Watch, Hex(0, 0)).unwrap();
        assert!(matches!(x.0.signs()[0].does, Does::Comes));
        x.theirs();
        assert_eq!((x.named(Ruse::Ambush), x.hp('W')), (Some('A'), 30));
        assert!(x.hp('b') < 30);
    }
}
/// The very first room teaches the game's best idea without a word: one of yours moves, and the Boar runs into a friend.
#[test]
fn in_the_first_room_of_all_a_beast_can_be_turned_on_a_friend() {
    for seed in 0..60 {
        let mut run = Run::new(seed);
        // Whichever three go.
        for id in run.people.iter().filter(|p| p.name as u64 != seed % 4).map(|p| p.id).collect::<Vec<_>>() { assert!(run.choose(id)) }
        run.go();
        let f = run.fight().unwrap();
        assert!(f.turns(), "{seed}");
        assert!(!f.units.iter().any(|u| u.is(Quirk::Sleepwalker)), "{seed}: somebody can't be placed");
    }
}
/// Whoever has only runners left may let them go. Not before.
#[test]
fn runners_may_be_let_go() {
    let mut x = field("A..W..b. ......m.", "AWbm");
    x.u('b').runs = Some(0);
    assert!(!x.0.routed() && x.0.release().is_empty() && x.0.over.is_none());
    x.u('m').runs = Some(1);
    assert_eq!(x.0.release(), [Event::Gone(id('b')), Event::Gone(id('m')), Event::Over(true)]);
    assert!(x.0.over == Some(true) && x.u('b').away && x.u('m').away);
}
/// Whoever can shoot from where they are stays there, unless it burns. Whoever has to walk goes where fewer can bite.
#[test]
fn nobody_walks_without_need() {
    let mut x = field("....... A...b..", "Ab");
    let (at, foe) = (x.u('A').at, x.u('b').at);
    assert_eq!(x.0.stand(0, foe, None), Some(at));
    x.0.fire[at.idx()] = 1;
    assert_ne!(x.0.stand(0, foe, None), Some(at));
}

#[test]
fn how_often_is_said_in_words() {
    assert_eq!([DEATH, FLIGHT, RISES, CRITICAL].map(often), ["one time in four", "two times in three", "one time in three", "one time in ten"]);
}
