use everybody_codes::event2024::quest06::*;

const EXAMPLE1: &str = "\
RR:A,B,C
A:D,E
B:F,@
C:G,H
D:@
E:@
F:@
G:@
H:@
ANT: BUG
BUG: ANT";

#[test]
fn part1_test() {
    assert_eq!(part1(EXAMPLE1), "RRB@");
}

#[test]
fn part2_test() {
    assert_eq!(part2(EXAMPLE1), "RB@");
}

#[test]
fn part3_test() {
    assert_eq!(part3(EXAMPLE1), "RB@");
}
