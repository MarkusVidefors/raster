// Written by Markus Videfors

use crate::rand::Rand;
use crate::sieve::Sieve;

#[derive(Debug, PartialEq, Eq)]
pub struct Factor {
    pub val: u64,
    pub exp: u64,
}

pub struct Factors(pub Vec<Factor>);

impl Factors {
    pub fn new_with_sieve(n: u64, sieve: &Sieve) -> Self {
        let mut uncollected_factors = calc_factors(n, sieve);
        let mut factors = Vec::new();

        // Collect the factors into Factor structs
        // Not the most efficient way but there shouldnt be particularly many elements in the vec
        // anyways
        while uncollected_factors.len() > 0 {
            let f = uncollected_factors[0];
            let start_len = uncollected_factors.len();
            uncollected_factors.retain(|x| *x != f);
            let end_len = uncollected_factors.len();
            factors.push(Factor {
                val: f,
                exp: (start_len - end_len) as u64,
            })
        }

        Self { 0: factors }
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

fn calc_factors(mut n: u64, sieve: &Sieve) -> Vec<u64> {
    if let Some(val) = (sieve.max as u64).checked_pow(3) {
        // This factorization method relies on the fact that if we factor out all primes below
        // some number x and n is smaller than x^3 then the remaining value of n (if still greater than x) must be prime
        // or have exactly two prime factors greater than n.
        assert!(val > n);
    }

    let is_prime = |x: u64| -> bool {
        if x <= sieve.max as u64 {
            return sieve.is_prime(x as u32);
        } else {
            return check_prime_miller(x);
        }
    };

    if is_prime(n) {
        return vec![n];
    }

    let mut result = Vec::new();
    let mut primes = sieve.primes.iter();
    while let Some(prime) = primes.next() {
        let prime = *prime as u64;
        if prime * prime > n {
            break;
        }
        while n % prime == 0 {
            n /= prime;
            result.push(prime);
        }
    }

    if is_prime(n) {
        result.push(n);
    } else if n > 1 {
        // n should have exactly two prime factors left, both greater than sieve.max
        let f = pollards_rho(n);
        assert!(f > sieve.max as u64);
        assert!(f != n);

        result.push(f);
        result.push(n / f);
    }

    result
}

fn pollards_rho(n: u64) -> u64 {
    let mut rng = Rand::default();

    if n == 1 {
        return 1;
    } else if n % 2 == 0 {
        return 2;
    }

    loop {
        let c: u128 = rng.rand_range(0, n) as u128;
        let f = |x: u64| -> u64 {
            let x = x as u128;
            ((x * x + c) % n as u128) as u64
        };

        let mut i: u64 = rng.rand_range(2, n);
        let mut j = i;
        let mut d = 1;

        while d == 1 {
            i = f(i);
            j = f(f(j));
            d = gcd(i.abs_diff(j), n);
        }

        if d == n {
            continue;
        }

        return d;
    }
}

fn check_prime_miller(p: u64) -> bool {
    // Depending on the size of p we only need to test a few bases to know for certain if p is
    // prime or not. The bases used in this implementation works up til the number below
    // https://en.wikipedia.org/wiki/Miller%E2%80%93Rabin_primality_test#Testing_against_small_sets_of_bases
    //assert!(p < 341550071728321);
    //let bases = [2, 3, 5, 7, 11, 13, 17];

    let mut rng = Rand::default();
    let p = p as u128;

    match p {
        0 | 1 => return false,
        2 => return true,
        x if x % 2 == 0 => return false,
        _ => (),
    }

    let s = (p - 1).trailing_zeros();
    let d = (p - 1) >> s;
    assert!(s > 0);

    let k = 20;
    for _ in 0..k {
        let a = rng.rand_range(2, p as u64 - 2) as u128;
        let mut x: u128 = mod_pow(a, d, p);
        let mut y = 0;
        for _ in 0..s {
            y = x * x % p;
            if y == 1 && x != 1 && x != p - 1 {
                return false;
            }
            x = y;
        }
        if y != 1 {
            return false;
        }
    }

    return true;
}

fn mod_pow(base: u128, exp: u128, modulo: u128) -> u128 {
    // Use u128 for internal calculations
    let mut base = base as u128;
    let mut exp = exp as u128;
    let modulo = modulo as u128;
    let mut result = 1;

    assert!((modulo - 1).checked_mul(modulo - 1).is_some());

    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % modulo;
        }
        base = base * base % modulo;
        exp >>= 1;
    }

    result
}
