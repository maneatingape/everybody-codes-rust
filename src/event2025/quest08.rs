use crate::util::integer::*;
use crate::util::parse::*;

pub fn part1(notes: &str) -> usize {
    parse(notes).iter().filter(|(start, end)| end - start == 16).count()
}

pub fn part2(notes: &str) -> i32 {
    let mut links = vec![Vec::new(); 257];
    let mut frequency = vec![0; 258];
    let mut result = 0;

    for (start, end) in parse(notes) {
        links[start].push(end);
    }

    for (start, ends) in links.iter().enumerate() {
        for &end in ends {
            result += frequency[start + 1..end].iter().sum::<i32>();
        }

        for &end in ends {
            frequency[end] += 1;
        }
    }

    result
}

pub fn part3(notes: &str) -> i32 {
    let mut links = vec![Vec::new(); 257];
    let mut delta = vec![0; 258];
    let mut result = 0;

    for (start, end) in parse(notes) {
        links[start].push(end);
        delta[start + 1] += 1;
        delta[end] -= 1;
    }

    for start in 1..255 {
        for &end in &links[start] {
            delta[end] += 2;
            delta[end + 1] -= 1;
        }

        for &end in &links[start - 1] {
            delta[end] -= 1;
            delta[end + 1] += 2;
        }

        let mut cuts = 0;

        for &next in &delta[start + 2..257] {
            cuts += next;
            result = result.max(cuts);
        }
    }

    result
}

fn parse(notes: &str) -> Vec<(usize, usize)> {
    let nails: Vec<_> = notes.iter_unsigned::<usize>().collect();
    nails.array_windows().map(|&[a, b]| a.minmax(b)).collect()
}
