use everybody_codes::event2025::quest01::*;

const EXAMPLE1: &str = "\
Vyrdax,Drakzyph,Fyrryn,Elarzris

R3,L2,R3,L1";

#[test]
fn part1_test() {
    assert_eq!(part1(EXAMPLE1), "Fyrryn");
}

#[test]
fn part2_test() {
    assert_eq!(part2(EXAMPLE1), "Elarzris");
}

#[test]
fn part3_test() {
    assert_eq!(part3(EXAMPLE1), "Fyrryn");
}
