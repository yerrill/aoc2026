use std::fs::read_to_string;

fn triangle(n: usize) -> usize {
    (n * (n + 1)) / 2
}

fn inverse_triangle(x: usize) -> usize {
    ((8 * x + 1).isqrt() + 1) / 2
}

fn group_position(x: usize, n: usize) -> usize {
    x - triangle(n - 1)
}

fn previous_index(i: usize, seed_len: usize) -> usize {
    let x = i - seed_len;
    let n = inverse_triangle(x);
    let k = group_position(x, n);
    2 * n - 2 - k
}

fn trace(position: usize, seed_len: usize) -> usize {
    let mut i = position;

    while i >= seed_len {
        i = previous_index(i, seed_len);
    }

    i
}

fn decrypt(seed: &str, start: usize, length: usize) -> String {
    let seed_len = seed.len();

    (start - 1..start + length - 1)
        .map(|i| seed.chars().nth(trace(i, seed_len)).unwrap())
        .collect()
}

fn main() {
    let input = read_to_string("../input/day08.txt").unwrap();

    let (seed, start, length) = {
        let (seed_str, rest) = input.split_once("\n").unwrap();
        let (start_str, rest) = rest.split_once("\n").unwrap();
        let (length_str, _) = rest.split_once("\n").unwrap();

        (
            seed_str.trim_prefix("Seed: ").to_owned(),
            start_str
                .trim_prefix("Password start: ")
                .parse::<usize>()
                .unwrap(),
            length_str
                .trim_prefix("Password length: ")
                .parse::<usize>()
                .unwrap(),
        )
    };

    let pass_1 = decrypt(&seed, start, length);
    println!("Part 2: {pass_1}");

    let pass_2 = decrypt(&seed, start + 100_000_000_000_000, length);
    println!("Part 2: {pass_2}");
}
