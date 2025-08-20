// Written by Markus Videfors

mod input_reader;
mod output_writer;
use std::{collections::HashMap, time::Instant};

use input_reader::InputReader;
use output_writer::OutputWriter;

mod factorization;
mod rand;
mod sieve;

use sieve::Sieve;

use factorization::*;

fn lin_factorization(mut n: u64) -> Vec<Factor> {
    fn create_factor(i: u64, n: &mut u64) -> Option<Factor> {
        let mut f = Factor { val: i, exp: 0 };
        while *n % i == 0 {
            f.exp += 1;
            *n = *n / i;
        }
        if f.exp != 0 {
            Some(f)
        } else {
            None
        }
    }

    let mut factors = Vec::new();
    if let Some(f) = create_factor(2, &mut n) {
        factors.push(f);
    }

    let mut i: u64 = 3;
    // Below sqrt operation is correct up to at least 10^16
    loop {
        if let Some(f) = create_factor(i, &mut n) {
            factors.push(f);
        }
        if i * i >= n as u64 {
            break;
        }
        i += 2;
    }

    if n > 2 {
        factors.push(Factor { val: n, exp: 1 });
    }

    factors
}

fn calc_divisors(prime_factors: Factors) -> Vec<u64> {
    let mut result = Vec::with_capacity(50);
    result.push(1);
    for factor in prime_factors.0 {
        let len = result.len();
        for i in 0..len {
            let mut x = 1;
            let n = result[i];
            for _ in 0..factor.exp {
                x = x * factor.val;
                result.push(n * x)
            }
        }
    }
    result
}

enum Parity {
    Even,
    Odd,
}

impl Parity {
    fn flipped(&self) -> Self {
        match self {
            Parity::Even => Parity::Odd,
            Parity::Odd => Parity::Even,
        }
    }
}

fn calc_subsets(prime_factors: Vec<Factor>) -> Vec<(u64, Parity)> {
    let mut result = vec![(1, Parity::Even)];
    for prime in prime_factors {
        let len = result.len();
        for i in 0..len {
            let n = &result[i];
            result.push((prime.val * n.0, n.1.flipped()));
        }
    }
    result.remove(0); // Remove the 1
    result
}

fn prime_solve(n: u64, sieve: &Sieve) -> u64 {
    let prime_factors = Factors::new_with_sieve(n, sieve);

    let divisors = calc_divisors(prime_factors);

    let mut num_lines = 0;
    for div in divisors {
        let ndiv = n / div;
        num_lines += calc_num_lines(ndiv, sieve);
    }

    num_lines * 2 + 1
}

fn calc_num_lines(n: u64, sieve: &Sieve) -> u64 {
    let max_count = n / 2;
    let mut pos_count = 0;
    let mut neg_count = 0;

    let p = Factors::new_with_sieve(n + 1, sieve);
    let subset_products = calc_subsets(p.0);

    for (product, parity) in subset_products {
        match parity {
            Parity::Even => pos_count += max_count / product,
            Parity::Odd => neg_count += max_count / product,
        }
    }

    max_count + pos_count - neg_count
}

fn main() {
    let mut input = InputReader::new();
    let mut output = OutputWriter::new();

    //let mut cache = HashMap::new();
    let sieve = Sieve::new(10u32.pow(5));

    let t: usize = input.next();
    for _ in 0..t {
        let n: u64 = input.next();
        output.println(prime_solve(n, &sieve));
    }
}

//
// fn naive_solve(n: u64) -> u64 {
//     let mut num_lines = 0;
//
//     for x in (n / 2) + 1..=n {
//         for y in (n - x + 1)..x {
//             let g = gcd(x, y);
//             if x + y - g == n {
//                 num_lines += 1;
//             }
//         }
//     }
//
//     num_lines * 2 + 1
// }
//
// fn linear_solve(n: u64) -> u64 {
//     let prime_factors = prime_factorization(n);
//     let divisors = calc_divisors(prime_factors);
//
//     let mut count = 0;
//     for div in divisors {
//         let mut x = n;
//         let mut y = div;
//
//         while x > y {
//             if x % div == 0 && y % div == 0 && gcd(x / div, y / div) == 1 {
//                 count += 1;
//             }
//             x -= 1;
//             y += 1;
//         }
//     }
//
//     count = count * 2 + 1;
//     count
// }
//
