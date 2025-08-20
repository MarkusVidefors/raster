// Written by Markus Videfors

#[derive(Clone, Copy)]
struct BoolChunk(u8);

impl BoolChunk {
    fn new() -> Self {
        BoolChunk { 0: u8::MAX }
    }

    fn get(&self, i: u8) -> bool {
        self.0 & (1 << i) != 0
    }

    fn set_false(&mut self, i: u8) {
        self.0 &= !(1 << i);
    }
}

pub struct Sieve {
    pub max: u32,
    data: Vec<BoolChunk>,
    pub primes: Vec<u32>,
}

impl Sieve {
    pub fn new(n: u32) -> Self {
        let num_chunks = n / 8 + 1;
        let mut sieve = Sieve {
            max: n,
            data: vec![BoolChunk::new(); num_chunks as usize],
            primes: Vec::new(),
        };
        sieve.set_false(0);
        sieve.set_false(1);
        // Calculate sieve
        let mut i = 2;
        while i * i <= n {
            if sieve.is_prime(i) {
                sieve.primes.push(i);
                let mut j = i;
                while j * i <= n {
                    sieve.set_false(j * i);
                    j += 1;
                }
            }
            i += 1;
        }
        // We have found all primes up til n but we still need to fill out the vector with the
        // remaining primes
        while i <= n {
            if sieve.is_prime(i) {
                sieve.primes.push(i);
            }
            i += 1;
        }
        sieve
    }

    pub fn is_prime(&self, i: u32) -> bool {
        let x = i / 8;
        let y = i % 8;
        self.data[x as usize].get(y as u8)
    }

    fn set_false(&mut self, i: u32) {
        let x = i / 8;
        let y = i % 8;
        self.data[x as usize].set_false(y as u8)
    }
}
