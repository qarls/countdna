use clap::Parser;

const ABOUT_MESSAGE: &str = "This program counts the number of DNA bases, in order of Adenine, Cytosine, Guanine then Thymine.";

#[derive(Parser)]
#[command(version, about = ABOUT_MESSAGE, long_about = None)]
struct Cli {
    /// Use a string
    dna_strand: String,
}

struct BaseCount {
    adenine: u32,
    cytosine: u32,
    guanine: u32,
    thymine: u32,
}

impl BaseCount {
    fn count(&mut self, strand: &String) {
        for c in strand.chars() {
            match c {
                'A' => self.adenine += 1,
                'C' => self.cytosine += 1,
                'G' => self.guanine += 1,
                'T' => self.thymine += 1,
                _ => panic!(
                    "Invalid character read:
    characters other than capitalized 'ATCG' read",
                ),
            }
        }
    }

    fn print_count(&self) {
        println!(
            "{a} {c} {g} {t}",
            a = self.adenine,
            c = self.cytosine,
            g = self.guanine,
            t = self.thymine,
        );
    }
}

fn main() {
    let args = Cli::parse();
    let query = args.dna_strand; //.as_deref().unwrap_or("");

    //initialize current count at 0
    let mut count_current = BaseCount {
        adenine: 0,
        cytosine: 0,
        guanine: 0,
        thymine: 0,
    };

    //count for bases, panicking on invalid read
    count_current.count(&query);
    //then print
    count_current.print_count();
}
