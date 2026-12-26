use everybody_codes::event2025::quest10::*;

const EXAMPLE1: &str = "\
...SSS.......
.S......S.SS.
..S....S...S.
..........SS.
..SSSS...S...
.....SS..S..S
SS....D.S....
S.S..S..S....
....S.......S
.SSS..SS.....
.........S...
.......S....S
SS.....S..S..";

const EXAMPLE2: &str = "\
...SSS##.....
.S#.##..S#SS.
..S.##.S#..S.
.#..#S##..SS.
..SSSS.#.S.#.
.##..SS.#S.#S
SS##.#D.S.#..
S.S..S..S###.
.##.S#.#....S
.SSS.#SS..##.
..#.##...S##.
.#...#.S#...S
SS...#.S.#S..";

const EXAMPLE3: &str = "\
SSS
..#
#.#
#D.";

const EXAMPLE4: &str = "\
SSS
..#
..#
.##
.D#";

const EXAMPLE5: &str = "\
..S..
.....
..#..
.....
..D..";

const EXAMPLE6: &str = "\
.SS.S
#...#
...#.
##..#
.####
##D.#";

const EXAMPLE7: &str = "\
SSS.S
.....
#.#.#
.#.#.
#.D.#";

#[test]
fn part1_test() {
    assert_eq!(part1_testable(EXAMPLE1, 3), 27);
}

#[test]
fn part2_test() {
    assert_eq!(part2_testable(EXAMPLE2, 3), 27);
}

#[test]
fn part3_test() {
    assert_eq!(part3(EXAMPLE3), 15);
    assert_eq!(part3(EXAMPLE4), 8);
    assert_eq!(part3(EXAMPLE5), 44);
    assert_eq!(part3(EXAMPLE6), 4406);
    assert_eq!(part3(EXAMPLE7), 13033988838);
}
