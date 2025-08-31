use std::env;

struct BaseCount {
    adenine: u32,
    cytosine: u32,
    guanine: u32,
    thymine: u32,
}

fn main() {
    //based on Rust book std env::args command
    // should switch to clap?
    let query: String = env::args().nth(1).expect("No readable DNA string given");

    let mut count_current = BaseCount {
        adenine: 0,
        cytosine: 0,
        guanine: 0,
        thymine: 0,
    };

    for c in query.chars() {
        match c {
            'A' => count_current.adenine += 1,
            'C' => count_current.cytosine += 1,
            'G' => count_current.guanine += 1,
            'T' => count_current.thymine += 1,
            _ => panic!(
                "Invalid character read:
characters other than capitalized 'ATCG' read",
            ),
        }
    }

    println!(
        "{a} {c} {g} {t}",
        a = count_current.adenine,
        c = count_current.cytosine,
        g = count_current.guanine,
        t = count_current.thymine,
    );
}
