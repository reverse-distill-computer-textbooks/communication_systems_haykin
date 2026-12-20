// Integer baseband PAM over a toy cable.
const PULSE: [i32; 3] = [1, 2, -1];
const LEVELS: [i32; 4] = [-3, -1, 1, 3];

fn detect(received: [i32; 3]) -> i32 {
    let projection: i32 = received.into_iter().zip(PULSE).map(|(v, p)| v * p).sum();
    let energy: i32 = PULSE.into_iter().map(|p| p * p).sum();
    LEVELS.into_iter().min_by_key(|&a| (a * a * energy - 2 * a * projection, a)).unwrap()
}

fn reference(received: [i32; 3]) -> i32 {
    LEVELS.into_iter().min_by_key(|&a| {
        let distance: i32 = received.into_iter().zip(PULSE).map(|(v,p)| (v-a*p).pow(2)).sum();
        (distance, a)
    }).unwrap()
}

fn main() {
    let mut checks = 0;
    for a in LEVELS {
        for i in -4..=4 {
            for j in -4..=4 {
                for k in -4..=4 {
                    let y = std::array::from_fn(|q| a * PULSE[q] + [i,j,k][q]);
                    assert_eq!(detect(y), reference(y));
                    checks += 1;
                }
            }
        }
    }
    assert_eq!(detect([0,0,0]), -1);
    assert_eq!(detect([3,5,-2]), 3);
    println!("pam_fixtures={checks} tie={} example={}", detect([0,0,0]), detect([3,5,-2]));
}
