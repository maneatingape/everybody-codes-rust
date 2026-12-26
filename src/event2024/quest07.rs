use std::collections::BTreeMap;

const TRACK1: &str = "=";

const TRACK2: &str = "\
-=++=-==++=++=-=+=-=+=+=--=-=++=-==++=-+=-=+=-=+=+=++=-+==++=++=-=-=---=++==--\
+++==++=+=--==++==+++=++=+++=--=+=-=+=-+=-+=-+-=+=-=+=-+++=+==++++==---=+=+=-=";

const TRACK3: &str = "\
+=+++===-+++++=-==+--+=+===-++=====+--===++=-==+=++====-==-===+=+=--==++=+========-==\
=====++--+++=-++=-+=+==-=++=--+=-====++--+=-==++======+=++=-+==+=-==++=-=-=---++=-=++\
==++===--==+===++===---+++==++=+=-=====+==++===--==-==+++==+++=++=+===--==++--===+===\
==-=++====-+=-+--=+++=-+-===++====+++--=++====+=-=+===+=====-+++=+==++++==----=+=+=-=";

pub fn part1(notes: &str) -> String {
    ranking(notes, TRACK1)
}

pub fn part2(notes: &str) -> String {
    ranking(notes, TRACK2)
}

pub fn part3(notes: &str) -> u64 {
    let (_, rival_plan) = parse(notes).next().unwrap();
    let rival_score = score(TRACK3, 11, &rival_plan);
    let mut wins = 0;

    permutations(&mut String::new(), [5, 3, 3], &mut |plan| {
        wins += u64::from(score(TRACK3, 11, plan) > rival_score);
    });

    wins
}

fn parse(notes: &str) -> impl Iterator<Item = (&str, String)> {
    notes.lines().map(|line| {
        let (prefix, suffix) = line.split_once(':').unwrap();
        (prefix, suffix.replace(',', ""))
    })
}

fn ranking(notes: &str, track: &str) -> String {
    let result: BTreeMap<_, _> =
        parse(notes).map(|(name, plan)| (score(track, 10, &plan), name)).collect();
    result.into_values().rev().collect()
}

fn score(track: &str, laps: usize, plan: &str) -> u64 {
    track
        .bytes()
        .cycle()
        .zip(plan.bytes().cycle())
        .take(track.len() * laps)
        .scan(10, |power, (terrain, segment)| {
            match if terrain == b'=' { segment } else { terrain } {
                b'+' => *power += 1,
                b'-' => *power -= 1,
                _ => (),
            }
            Some(*power)
        })
        .sum()
}

fn permutations(plan: &mut String, remaining: [u8; 3], f: &mut impl FnMut(&str)) {
    if remaining == [0; 3] {
        f(plan);
    } else {
        for (index, segment) in "+-=".chars().enumerate() {
            if remaining[index] > 0 {
                let mut next = remaining;
                next[index] -= 1;

                plan.push(segment);
                permutations(plan, next, f);
                plan.pop();
            }
        }
    }
}
