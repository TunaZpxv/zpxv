const LIMIT: usize = 10_000_000;

fn main() {
    let mut is_prime = vec![1u8; LIMIT];
    is_prime[0] = 0;
    is_prime[1] = 0;

    let mut i = 2;
    while i * i < LIMIT {
        if is_prime[i] == 1 {
            let mut j = i * i;
            while j < LIMIT {
                is_prime[j] = 0;
                j += i;
            }
        }
        i += 1;
    }

    let mut count: i64 = 0;
    for k in 2..LIMIT {
        if is_prime[k] == 1 {
            count += 1;
        }
    }
    println!("{}", count);
}
