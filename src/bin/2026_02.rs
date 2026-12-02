// SPDX-FileCopyrightText: © 2025 hashcatHitman
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

use core::fmt::{self, Display};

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

impl Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", Into::<char>::into(*self))
    }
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

impl From<Waypoint> for usize {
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

impl From<Waypoint> for char {
    fn from(value: Waypoint) -> Self {
        match value {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }
}

const DISTANCE_TABLE: [[usize; 6]; 6] = {
    let mut output = [[42; 6]; 6];

    let mut curr_pos = 0;

    while curr_pos < 6 {
        let mut dest_pos = 0;
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "Should be fine."
        )]
        #[expect(clippy::indexing_slicing, reason = "Constant context.")]
        while dest_pos < 6 {
            let distance = (dest_pos as i8)
                .strict_sub(curr_pos as i8)
                .strict_rem_euclid(6) as usize;

            output[curr_pos][dest_pos] =
                if distance == 0 { 6_usize } else { distance };
            dest_pos = dest_pos.strict_add(1);
        }
        curr_pos = curr_pos.strict_add(1);
    }

    output
};

fn part_1(program: &str) -> usize {
    let mut distance: usize = 0;
    let mut state = Waypoint::Red;

    #[expect(clippy::indexing_slicing, reason = "Should be within bounds.")]
    for instruction in
        program.chars().filter_map(|ch| Waypoint::try_from(ch).ok())
    {
        let curr_pos: usize = state.into();
        let dest_pos: usize = instruction.into();

        distance = distance.strict_add(DISTANCE_TABLE[curr_pos][dest_pos]);
        state = instruction;
    }

    distance
}

fn part_2(program: &str) -> usize {
    let mut distance: usize = 0;
    let mut state = Waypoint::Red;
    let mut original_program: Vec<Waypoint> = program
        .chars()
        .filter_map(|ch| Waypoint::try_from(ch).ok())
        .collect();
    let mut new_program: Vec<Waypoint> =
        Vec::with_capacity(original_program.len());

    #[expect(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        reason = "Should be fine."
    )]
    while !original_program.is_empty() {
        let curr_pos: usize = state.into();

        let best = original_program
            .iter()
            .enumerate()
            .max_by_key(|&(_index, instruction)| {
                let dest_pos: usize = (*instruction).into();
                DISTANCE_TABLE[curr_pos][dest_pos]
            })
            .unwrap()
            .0;
        let yoinked = original_program.remove(best);
        new_program.push(yoinked);

        let dest_pos: usize = yoinked.into();

        distance = distance.strict_add(DISTANCE_TABLE[curr_pos][dest_pos]);
        state = yoinked;
    }

    let new_program_str: String =
        new_program.into_iter().map(Into::<char>::into).collect();

    println!("Rewritten to: {new_program_str}");

    distance
}

fn main() {
    let result_1 = part_1(REAL_INPUT);
    let result_2 = part_2(REAL_INPUT);

    println!("Part 1: {result_1}");
    println!("Part 2: {result_2}");
}

#[cfg(test)]
mod test {
    use crate::{REAL_INPUT, part_1, part_2};

    const EXAMPLE_INPUT_0: &str =
        include_str!("../data/2026/02/example_0.txt").trim_ascii();
    const EXAMPLE_INPUT_1: &str =
        include_str!("../data/2026/02/example_1.txt").trim_ascii();
    const EXAMPLE_INPUT_2: &str =
        include_str!("../data/2026/02/example_2.txt").trim_ascii();
    const EXAMPLE_INPUT_3: &str =
        include_str!("../data/2026/02/example_3.txt").trim_ascii();
    const EXAMPLE_INPUT_4: &str =
        include_str!("../data/2026/02/example_4.txt").trim_ascii();
    const EXAMPLE_INPUT_5: &str =
        include_str!("../data/2026/02/example_5.txt").trim_ascii();
    const EXAMPLE_INPUT_6: &str =
        include_str!("../data/2026/02/example_6.txt").trim_ascii();
    const EXAMPLE_INPUT_7: &str =
        include_str!("../data/2026/02/example_7.txt").trim_ascii();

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

    #[test]
    fn part_2_example_4() {
        let result = part_2(EXAMPLE_INPUT_4);
        assert_eq!(result, 32);
    }

    #[test]
    fn part_2_example_5() {
        let result = part_2(EXAMPLE_INPUT_5);
        assert_eq!(result, 33);
    }

    #[test]
    fn part_2_example_6() {
        let result = part_2(EXAMPLE_INPUT_6);
        assert_eq!(result, 55);
    }

    #[test]
    fn part_2_example_7() {
        let result = part_2(EXAMPLE_INPUT_7);
        assert_eq!(result, 103);
    }

    #[test]
    fn part_2_answer() {
        let result = part_2(REAL_INPUT);
        assert_eq!(result, 6097);
    }
}
