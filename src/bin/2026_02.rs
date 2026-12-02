// SPDX-FileCopyrightText: © 2025 hashcatHitman
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

const REAL_INPUT: &str = include_str!("../data/2026/02/input.txt").trim_ascii();

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            other => Err(other),
        }
    }
}

impl From<Waypoint> for i8 {
    fn from(value: Waypoint) -> Self {
        match value {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5,
        }
    }
}

fn part_1(program: &str) -> usize {
    let mut distance: usize = 0;
    let mut state = Waypoint::Red;

    #[expect(clippy::expect_used, reason = "I feel fine using it here.")]
    for instruction in
        program.chars().filter_map(|ch| Waypoint::try_from(ch).ok())
    {
        let curr_pos: i8 = state.into();
        let dest_pos: i8 = instruction.into();

        distance = distance.strict_add(
            dest_pos
                .strict_sub(curr_pos)
                .strict_rem_euclid(6)
                .try_into()
                .map(|n| if n == 0 { 6_usize } else { n })
                .expect("rem_euclid always returns non-negative values"),
        );
        state = instruction;
    }

    distance
}

fn main() {
    let result_1 = part_1(REAL_INPUT);

    println!("Part 1: {result_1}");
}

#[cfg(test)]
mod test {
    use crate::{REAL_INPUT, part_1};

    const EXAMPLE_INPUT_0: &str =
        include_str!("../data/2026/02/example_0.txt").trim_ascii();
    const EXAMPLE_INPUT_1: &str =
        include_str!("../data/2026/02/example_1.txt").trim_ascii();
    const EXAMPLE_INPUT_2: &str =
        include_str!("../data/2026/02/example_2.txt").trim_ascii();
    const EXAMPLE_INPUT_3: &str =
        include_str!("../data/2026/02/example_3.txt").trim_ascii();

    #[test]
    fn part_1_example_0() {
        let result = part_1(EXAMPLE_INPUT_0);
        assert_eq!(result, 16);
    }

    #[test]
    fn part_1_example_1() {
        let result = part_1(EXAMPLE_INPUT_1);
        assert_eq!(result, 11);
    }

    #[test]
    fn part_1_example_2() {
        let result = part_1(EXAMPLE_INPUT_2);
        assert_eq!(result, 30);
    }

    #[test]
    fn part_1_example_3() {
        let result = part_1(EXAMPLE_INPUT_3);
        assert_eq!(result, 35);
    }

    #[test]
    fn part_1_answer() {
        let result = part_1(REAL_INPUT);
        assert_eq!(result, 3714);
    }
}
