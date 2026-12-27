//! How often a sensible player beats each keeper, in the weather of the place. Every keeper of the new story is
//! included as soon as a chunk adds one: see `Duel::target`.
//! `cargo test balance_report -- --nocapture` prints the table.
use lanternkin::{
    battle::*,
    data::*,
    game::Game,
    story::{self, DELUXE},
    world::maps::*,
};

/// Fair win rates in per cent, low and high. Anyone not listed is an ordinary keeper: 75 to 100.
const FAIR: &[(usize, u32, u32)] = &[
    (8, 55, 75),  // Marlo
    (15, 50, 75), // Nerith
    (20, 55, 75), // Frith
    (2, 85, 95),  // Brindle
    (5, 55, 75),  // Sable
    (24, 55, 75), // Tolla
    (26, 55, 75), // Cole
    (30, 55, 80), // Ansel
    (31, 65, 90), // Wyn
    (32, 75, 95), // Ilex
    (33, 50, 75), // Maren
];

const UMBRAHART: (u32, u32) = (65, 90);

/// The same for two against two. Each kin that is out goes for the foe it can hurt most; an ally is newly made each time.
fn play_pair(g: &Game, d: &story::Duel, theirs: &[(u16, u8)], teams: &[Vec<(u16, u8)>], heal: usize) -> (u32, f32) {
    let r = &mut Rng(77);
    let make = |t: &[(u16, u8)]| t.iter().map(|t| Kin::new(t.0, t.1)).collect::<Vec<_>>();
    let (mut wins, mut turns) = (0, 0);
    for round in 0..ROUNDS {
        let ally = if let story::Pair::With(who) = d.pair { Some(who(g)) } else { None };
        let mine = make(&teams[round % teams.len()]);
        let mut b = Battle::pair(&DELUXE, Weather::Clear, Foe::Keeper(d.flag), mine, make(theirs), ally);
        let mut heals = 2;
        while b.over.is_none() {
            turns += 1;
            assert!(turns < 200 * ROUNDS, "endless battle vs {}", d.who.name);
            if b.need_swap {
                let i = (0..b.own().len()).find(|&i| b.may_step_in(i)).unwrap();
                b.send_in(i);
                continue;
            }
            let mut acts = [None; 2];
            for place in b.commanded() {
                let me = b.kin(place);
                if me.hp * 3 < me.max_hp() && heals > 0 {
                    heals -= 1;
                    acts[place / 2] = Some(Action::Item(heal, b.sides[place].at));
                    continue;
                }
                let foes = b.foes_of(place);
                let best = (0..me.moves.len())
                    .filter(|&i| b.affordable(place, i))
                    .flat_map(|i| foes.iter().map(move |&foe| (i, foe)))
                    .max_by_key(|&(i, foe)| b.estimate_on(place, foe, &MOVES[me.moves[i] as usize]) as i32);
                acts[place / 2] = Some(best.map_or(Action::Brace, |(i, _)| Action::Move(i)));
                b.aim[place] = best.map_or(FOE, |(_, foe)| foe);
            }
            b.turn_pair(acts, r);
            b.steps.clear();
        }
        wins += (b.over == Some(Outcome::Won)) as usize;
    }
    (((wins * 100 + ROUNDS / 2) / ROUNDS) as u32, turns as f32 / ROUNDS as f32)
}

/// Parties of well-grown kin, the strongest of this level.
fn peers(top: u8, n: usize) -> Vec<Vec<(u16, u8)>> {
    (0..8).map(|p| (0..n).map(|j| grown(top - (j as u8).div_ceil(2), p + j * 3)).collect()).collect()
}

/// A well-grown kin of this level.
fn grown(lvl: u8, pick: usize) -> (u16, u8) {
    (story::grown([50, 59, 65, 68, 71, 56, 62, 98][pick % 8], lvl), lvl)
}

const ROUNDS: usize = 1000;
/// Plays many battles simply: always the strongest move, two healing items, no swapping by choice. Win rate and turns.
/// Everyone starts from the same dice, so a new keeper elsewhere changes nobody's result.
fn play(foe: Foe, sky: Weather, theirs: &[(u16, u8)], teams: &[Vec<(u16, u8)>], heal: usize) -> (u32, f32) {
    let r = &mut Rng(77);
    let make = |t: &[(u16, u8)]| t.iter().map(|t| Kin::new(t.0, t.1)).collect::<Vec<_>>();
    let (mut wins, mut turns) = (0, 0);
    for round in 0..ROUNDS {
        let mut b = Battle::under(&DELUXE, sky, foe, make(&teams[round % teams.len()]), make(theirs));
        let mut heals = 2;
        while b.over.is_none() {
            turns += 1;
            assert!(turns < 200 * ROUNDS, "endless battle vs {foe:?}");
            if b.need_swap {
                let i = b.mine.iter().position(|k| k.alive()).unwrap();
                b.send_in(i);
                continue;
            }
            let me = b.kin(0);
            if me.hp * 3 < me.max_hp() && heals > 0 {
                heals -= 1;
                let i = b.sides[0].at;
                b.turn(Action::Item(heal, i), r);
                continue;
            }
            let best = (0..me.moves.len())
                .filter(|&i| b.affordable(0, i))
                .max_by_key(|&i| b.estimate(0, &MOVES[me.moves[i] as usize]) as i32);
            b.turn(best.map_or(Action::Brace, Action::Move), r);
            b.steps.clear();
        }
        wins += (b.over == Some(Outcome::Won)) as usize;
    }
    (((wins * 100 + ROUNDS / 2) / ROUNDS) as u32, turns as f32 / ROUNDS as f32)
}

#[test]
fn balance_report() {
    // The party the bot brings to the first story's rivals. Everyone later meets well-grown kin of their own level.
    let party: [&[(u16, u8)]; 11] = [
        &[(0, 5)],
        &[(2, 6), (6, 5)],
        &[(4, 10), (6, 9), (10, 8)],
        &[(0, 11), (10, 11), (6, 11)],
        &[(2, 12), (10, 12), (7, 13)],
        &[(5, 16), (11, 15), (19, 14)],
        &[(3, 17), (11, 16), (19, 15)],
        &[(1, 18), (11, 17), (13, 16)],
        &[(3, 22), (7, 21), (11, 21), (31, 20)],
        &[(5, 23), (17, 22), (11, 22)],
        &[(1, 25), (17, 25), (11, 24), (3, 24)],
    ];
    let top = |t: &[(u16, u8)]| t.iter().map(|k| k.1).max().unwrap();
    let place = |k: usize| MAPS.iter().position(|m| m.all().any(|e| matches!(e, Entity::Keeper(f, _) if *f == k)));
    let sky = |k: usize| place(k).map_or(Weather::Clear, story::sky);
    let mut off = vec![];
    let mut tell = |id: String, name: &str, sky: Weather, lvl: u8, (win, turns): (u32, f32), fair: (u32, u32)| {
        let ok = (fair.0..=fair.1).contains(&win);
        eprintln!(
            "{id:>3} {name:<18} lv{lvl:<2} {:<6} win {win:>3}%  fair {:>2} to {:<3} {turns:>4.1} turns{}",
            format!("{sky:?}"),
            fair.0,
            fair.1,
            if ok { "" } else { "  <--" }
        );
        if !ok {
            off.push(format!("{name} {win}%, not {} to {}", fair.0, fair.1));
        }
    };
    for (k, kp) in KEEPERS.iter().enumerate() {
        let lvl = top(kp.team);
        let teams = if k < 10 && k != 5 {
            vec![party[k].to_vec()]
        } else {
            peers(lvl, if lvl < 7 { 2 } else { 4 })
        };
        let fair = FAIR.iter().find(|f| f.0 == k).map_or((75, 100), |f| (f.1, f.2));
        tell(
            k.to_string(),
            kp.name,
            sky(k),
            lvl,
            play(Foe::Keeper(k), sky(k), kp.team, &teams, if k > 4 { HONEY } else { DEW }),
            fair,
        );
    }
    tell(
        "-".into(),
        "Umbrahart",
        story::sky(TALLOW),
        24,
        play(Foe::Boss, story::sky(TALLOW), &[(24, 24)], &[party[10].to_vec()], HONEY),
        UMBRAHART,
    );
    // The legends, in the weather of their lairs. Nobody here knows their tricks.
    for l in story::legends_a::legends().filter(|l| l.id > 0) {
        let w = story::sky(l.lair);
        tell(
            l.flag.to_string(),
            SPECIES[l.kin as usize].name,
            w,
            l.level,
            play(Foe::Rare(l.flag), w, &[(l.kin, l.level)], &peers(l.level, 4), HONEY),
            l.target,
        );
    }

    // The new story. Someone whose team depends on the player's first kin is met with each of the three, and that kin
    // comes along.
    for d in story::duels() {
        let firsts: &[u16] = if d.team.is_some() { &[0, 2, 4] } else { &[0] };
        for &first in firsts {
            let mut g = Game::new(1, None);
            if matches!(d.pair, story::Pair::With(_)) {
                g.party = vec![Kin::new(0, 25)];
            }
            g.story.first = Some(first);
            let team = d.line_up(&g);
            let lvl = top(&team);
            let mut teams = peers(
                lvl,
                match lvl {
                    0..=6 => 2,
                    7..=13 => 3,
                    _ if team.len() > 5 => 6,
                    _ => 4,
                },
            );
            // The first bout with Corrie comes minutes into the game, when there is only the one kin.
            if d.flag == 190 {
                teams = vec![vec![(first, 5)]];
            } else if d.team.is_some() {
                for t in &mut teams {
                    t[0] = (story::grown(first, lvl), lvl);
                }
            }
            let w = d.sky.unwrap_or(sky(d.flag));
            let id = if firsts.len() > 1 {
                format!("{}{}", d.flag, ['a', 'b', 'c'][first as usize / 2])
            } else {
                d.flag.to_string()
            };
            let heal = if lvl > 18 { HONEY } else { DEW };
            let result = match d.pair {
                story::Pair::No => play(Foe::Keeper(d.flag), w, &team, &teams, heal),
                _ => play_pair(&g, d, &team, &teams, heal),
            };
            tell(id, d.who.name, w, lvl, result, d.target);
        }
    }
    assert!(off.is_empty(), "outside the fair range: {off:#?}");
}

/// Whoever rises with the player past level 50 is as fair a match for kin of their own level there as before. That holds
/// for how long it takes, too. The levels tried are ones where neither side is only half-way to its next late move.
#[test]
fn an_even_match_at_fifty_is_one_at_eighty() {
    let mut off = vec![];
    for d in story::duels().filter(|d| d.late || d.again || matches!(d.pair, story::Pair::With(_))) {
        let rate = |level: u8| {
            let mut g = Game::new(1, None);
            g.story.first = Some(0);
            g.party = vec![Kin::new(0, level); 2];
            let team = d.line_up(&g);
            let teams = peers(team.iter().map(|kin| kin.1).max().unwrap(), team.len().clamp(4, 6));
            match d.pair {
                story::Pair::No => play(Foe::Keeper(d.flag), d.sky.unwrap_or(Weather::Clear), &team, &teams, HONEY),
                _ => play_pair(&g, d, &team, &teams, HONEY),
            }
        };
        let (at_home, beyond) = (rate(50), [65, 72, 80].map(rate));
        eprintln!("{:>3} {:<18} at 50 {at_home:?}, at 65, 72 and 80 {beyond:?}", d.flag, d.who.name);
        if beyond.iter().any(|now| now.0 < d.target.0 || now.0 > at_home.0 + 20 || now.1 > at_home.1 * 1.3) {
            off.push(d.who.name);
        }
    }
    assert!(off.is_empty(), "easier, harder or longer past level 50: {off:?}");
}
