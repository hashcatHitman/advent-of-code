// SPDX-FileCopyrightText: © 2025 hashcatHitman
//
// SPDX-License-Identifier: Apache-2.0 OR MIT

extern crate alloc;

use alloc::collections::btree_map::BTreeMap;
use core::panic;

const fn get_real_input() -> [u32; 2008] {
    const REAL_BYTES: &[u8; 8032] = include_bytes!("../data/2026/01/input.txt");
    const ID_WIDTH: usize = find_id_width(REAL_BYTES);

    #[expect(clippy::expect_used, reason = "Only used in const contexts.")]
    let chunk_array = *REAL_BYTES
        .as_chunks::<ID_WIDTH>()
        .0
        .as_array()
        .expect("only used in const contexts");

    parse_chunks(chunk_array)
}

const fn find_id_width<const LEN: usize>(bytes: &[u8; LEN]) -> usize {
    let mut width = 0;
    while width < LEN {
        width = width.strict_add(1);
        #[expect(
            clippy::indexing_slicing,
            reason = "Only used in const contexts."
        )]
        if bytes[width] == b'\n' {
            return width.strict_add(1);
        }
    }
    LEN
}

const fn parse_chunks<const ID_WIDTH: usize, const ID_COUNT: usize>(
    chunks: [[u8; ID_WIDTH]; ID_COUNT],
) -> [u32; ID_COUNT] {
    let mut chunk_index = 0;
    let mut output = [u32::MAX; ID_COUNT];
    while chunk_index < ID_COUNT {
        #[expect(
            clippy::indexing_slicing,
            clippy::panic,
            reason = "Only used in const contexts."
        )]
        if let Ok(line) = str::from_utf8(&chunks[chunk_index]) {
            let line = line.trim_ascii();
            if let Ok(id_number) = u32::from_str_radix(line, 10) {
                output[chunk_index] = id_number;
                chunk_index = chunk_index.strict_add(1);
            } else {
                panic!("failed to parse str as u32");
            }
        } else {
            panic!("failed to parse chunk into valid UTF-8 str");
        }
    }
    output
}

const REAL_INPUT: [u32; 2008] = get_real_input();

fn histogram<const LEN: usize>(input_array: [u32; LEN]) -> Vec<(u32, usize)> {
    let mut map: BTreeMap<u32, usize> = BTreeMap::new();

    for identifier in input_array {
        let _: usize = *map
            .entry(identifier)
            .and_modify(|count| *count = count.strict_add(1))
            .or_insert(1);
    }

    let mut vec: Vec<_> = map.into_iter().collect();
    vec.sort_by_key(|&(_id, count)| count);
    vec
}

fn part_1<const LEN: usize>(input_array: [u32; LEN]) -> u32 {
    let vec = histogram(input_array);

    vec.iter()
        .rev()
        .take(3)
        .map(|&(id, _count)| id)
        .fold(1, |acc, id| acc.strict_mul(id))
}

fn part_2<const LEN: usize>(input_array: [u32; LEN]) -> u32 {
    let vec = histogram(input_array);

    vec.iter()
        .take(3)
        .map(|&(id, _count)| id)
        .fold(1, |acc, id| acc.strict_mul(id))
}

fn main() {
    let result_1 = part_1(REAL_INPUT);
    let result_2 = part_2(REAL_INPUT);

    println!("Part 1: {result_1}");
    println!("Part 2: {result_2}");
}

#[cfg(test)]
mod test {
    use crate::{REAL_INPUT, find_id_width, parse_chunks, part_1, part_2};

    const fn get_example_input() -> [u32; 21] {
        const EXAMPLE_BYTES: &[u8; 63] =
            include_bytes!("../data/2026/01/example.txt");
        const ID_WIDTH: usize = find_id_width(EXAMPLE_BYTES);

        let chunk_array = *EXAMPLE_BYTES
            .as_chunks::<ID_WIDTH>()
            .0
            .as_array()
            .expect("only used in const contexts");

        parse_chunks(chunk_array)
    }

    const EXAMPLE_INPUT: [u32; 21] = get_example_input();

    #[test]
    fn part_1_example() {
        let result = part_1(EXAMPLE_INPUT);
        assert_eq!(result, 186_276);
    }

    #[test]
    fn part_1_answer() {
        let result = part_1(REAL_INPUT);
        assert_eq!(result, 228_101_132);
    }

    #[test]
    fn part_2_example() {
        let result = part_2(EXAMPLE_INPUT);
        assert_eq!(result, 193_050);
    }

    #[test]
    fn part_2_answer() {
        let result = part_2(REAL_INPUT);
        assert_eq!(result, 82_294_380);
    }
}
