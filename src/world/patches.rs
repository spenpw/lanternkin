//! Changes to maps from the outside: a door, a person or a thing on a map that somebody else drew.
use crate::features;
use crate::world::maps::*;

/// A change to a map drawn elsewhere.
#[derive(Clone, Copy)]
pub enum Patch {
    /// Map, spots, marker, the tile underneath, and who or what it is.
    Add(usize, &'static [(i32, i32)], char, char, Entity),
    /// Put something else where this marker stands.
    Swap(usize, char, Entity),
    /// Take away whatever this marker stands for, and leave its tile.
    Drop(usize, char),
}

// ---------------------------------------------------------------- maps
/// The game's maps: those drawn in home.rs and isles.rs, then every chunk's own, all with every patch applied.
pub fn settle_maps(drawn: &[Map]) -> Vec<Map> {
    let mut maps = drawn.to_vec();
    assert!(maps.len() == FROGWALK, "the story's maps start at {FROGWALK}, so new ones go at the very end");
    for c in features::all() {
        maps.extend_from_slice(c.maps);
    }
    for c in features::all() {
        patch(&mut maps, c.patches);
    }
    maps
}

/// Applies patches. The tables they make live as long as the game, like every other map.
pub fn patch(maps: &mut [Map], patches: &[Patch]) {
    for p in patches {
        let (Patch::Add(i, ..) | Patch::Swap(i, ..) | Patch::Drop(i, _)) = *p;
        let m = &mut maps[i];
        let mut rows: Vec<Vec<char>> = m.rows.iter().map(|r| r.chars().collect()).collect();
        let mut entities = m.entities.to_vec();
        match *p {
            Patch::Add(_, spots, mark, under, ent) => {
                assert!(
                    !entities.iter().any(|e| e.0 == mark) && !m.rows.iter().any(|r| r.contains(mark)),
                    "{}: marker {mark} is taken",
                    m.name
                );
                for &(x, y) in spots {
                    let was = m.raw(x, y);
                    assert!(
                        was != ' ' && !entities.iter().any(|e| e.0 == was),
                        "{}: {x},{y} is off the map or already taken",
                        m.name
                    );
                    if let Entity::If(_, shut, _) = ent {
                        assert!(
                            shut == was,
                            "{}: {x},{y} is {was} on the map, but {shut} until the condition holds",
                            m.name
                        );
                    }
                    assert!(
                        solid(was) || !solid(under),
                        "{}: {x},{y} can be walked on today, and must stay so",
                        m.name
                    );
                    rows[y as usize][x as usize] = mark;
                }
                entities.push((mark, under, ent));
            }
            Patch::Swap(_, mark, ent) => {
                entities
                    .iter_mut()
                    .find(|e| e.0 == mark)
                    .unwrap_or_else(|| panic!("{}: nothing at marker {mark}", m.name))
                    .2 = ent
            }
            Patch::Drop(_, mark) => {
                let at = entities
                    .iter()
                    .position(|e| e.0 == mark)
                    .unwrap_or_else(|| panic!("{}: nothing at marker {mark}", m.name));
                let under = entities.remove(at).1;
                for c in rows.iter_mut().flatten() {
                    if *c == mark {
                        *c = under;
                    }
                }
            }
        }
        let rows: Vec<&'static str> = rows.into_iter().map(|r| &*r.into_iter().collect::<String>().leak()).collect();
        (m.rows, m.entities) = (rows.leak(), entities.leak());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patches_add_swap_and_drop() {
        let base = MAPS[WICK];
        let person = Entity::Sign("Hello");
        let mut m = [base];
        patch(
            &mut m,
            &[
                Patch::Add(
                    0,
                    &[(0, 0), (1, 0)],
                    '(',
                    'D',
                    Entity::If(When::after(&[190]), 'T', &Entity::Sign("A door")),
                ),
                Patch::Swap(0, '7', person),
                Patch::Drop(0, '4'),
            ],
        );
        let mut flags = vec![false; N_FLAGS];
        assert_eq!((m[0].tile_in(0, 0, &flags), m[0].tile(1, 0)), ('T', 'D'));
        flags[190] = true;
        assert_eq!(m[0].tile_in(0, 0, &flags), 'D');
        let (x, y) = base.find('7').unwrap();
        assert!(matches!(m[0].ent(x, y), Some(Entity::Sign("Hello"))));
        let (x, y) = base.find('4').unwrap();
        assert!(m[0].ent(x, y).is_none() && m[0].raw(x, y) == '.');
        // Mistakes are caught the first time the game starts.
        let bad = |p: Patch| std::panic::catch_unwind(move || patch(&mut [MAPS[WICK]], &[p])).is_err();
        assert!(bad(Patch::Add(0, &[(2, 7)], '(', 'T', person)), "a path became a wall");
        assert!(bad(Patch::Add(0, &[(0, 0)], '7', 'T', person)), "a marker was used twice");
        assert!(
            bad(Patch::Add(0, &[(0, 0)], '(', 'D', Entity::If(When::ALWAYS, '%', &Entity::Boss))),
            "a wall changed its look early"
        );
        assert!(bad(Patch::Drop(0, '(')) && bad(Patch::Swap(0, '(', person)));
    }
}
