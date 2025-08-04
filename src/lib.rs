pub fn square(s: u32) -> u64 {
    if s == 0 || s > 64 {
        panic!("Square must be between 1 and 64");
    }
    1 << (s - 1)
}

pub fn total() -> u64 {
    (1..=64).map(|n| 1u64 << (n - 1)).sum()
}

//Bit shifting is a bitwise operation that moves
//the bits of number left << or right >>
//effectively multiplying or dividing by
// powers of 2.
