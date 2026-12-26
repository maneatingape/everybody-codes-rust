use std::collections::VecDeque;
use std::mem::swap;

use crate::util::iter::*;
use crate::util::parse::*;

struct Node<'a> {
    rank: u64,
    name: &'a str,
    children: [Option<usize>; 2],
}

impl Node<'_> {
    fn new(rank: u64, name: &str) -> Node<'_> {
        Node { rank, name, children: [None; 2] }
    }
}

pub fn part1(notes: &str) -> String {
    solve(notes, |_, _| ())
}

pub fn part2(notes: &str) -> String {
    solve(notes, |first, second| {
        swap(&mut first.rank, &mut second.rank);
        swap(&mut first.name, &mut second.name);
    })
}

pub fn part3(notes: &str) -> String {
    solve(notes, swap)
}

fn solve<'a>(notes: &'a str, swap: fn(&mut Node<'a>, &mut Node<'a>)) -> String {
    let mut tree = Vec::new();

    for line in notes.lines() {
        if line.starts_with("ADD") {
            let tokens = line.split(['[', ',', ']']).chunk::<3>();
            let size = tree.len();

            tree.extend(tokens.map(|[_, rank, name]| Node::new(rank.unsigned(), name)));

            if size > 0 {
                insert(&mut tree, size, 0);
                insert(&mut tree, size + 1, 1);
            }
        } else if line.starts_with("SWAP") {
            let index = line.unsigned::<usize>();
            let [first, second] = tree.get_disjoint_mut([2 * index - 2, 2 * index - 1]).unwrap();
            swap(first, second);
        }
    }

    format!("{}{}", bfs(&tree, 0), bfs(&tree, 1))
}

fn insert(nodes: &mut [Node<'_>], from: usize, to: usize) {
    let side = usize::from(nodes[from].rank >= nodes[to].rank);

    match nodes[to].children[side] {
        Some(next) => insert(nodes, from, next),
        None => nodes[to].children[side] = Some(from),
    }
}

fn bfs(nodes: &[Node<'_>], start: usize) -> String {
    let mut todo = VecDeque::from([(start, 0)]);
    let mut messages = Vec::new();

    while let Some((index, depth)) = todo.pop_front() {
        if messages.len() == depth {
            messages.push(String::new());
        }
        messages[depth].push_str(nodes[index].name);

        todo.extend(nodes[index].children.into_iter().flatten().map(|next| (next, depth + 1)));
    }

    messages.into_iter().rev().max_by_key(String::len).unwrap()
}
