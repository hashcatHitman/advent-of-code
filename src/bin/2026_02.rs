// SPDX-FileCopyrightText: © 2025 hashcatHitman
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

const REAL_INPUT: &str = include_str!("../data/2026/02/input.txt").trim_ascii();

fn part_1(program: &str) -> usize {
    0
}

fn main() {
    let result_1 = part_1(REAL_INPUT);

    println!("Part 1: {result_1}");
}

#[cfg(test)]
mod test {
    use crate::part_1;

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
}
