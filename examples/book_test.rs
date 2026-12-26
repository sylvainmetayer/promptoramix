//! Un coup de livre contre le moteur seul, parties appariées depuis la position :
//!   cargo run --release --example book_test -- candidats.tsv --ms 3000 --pairs 16 --threads 6 [--seed0 0]
//! `candidats.tsv` : `notation<TAB>coup du livre`. Par position, le coup de la
//! recherche en direct (`--ms`, trois essais, majoritaire) ; s'il est égal au coup du
//! livre, l'entrée n'ajoute rien et n'est pas jouée. Sinon, pour chaque graine, deux
//! parties : le coup du livre, puis le moteur seul. Les deux camps jouent ensuite avec
//! le même temps ; le nôtre a le livre, pas l'adversaire. Pour que les graines
//! diffèrent, les deux premières réponses adverses sont tirées parmi leurs trois
//! meilleurs coups (0 : 1/2, 1 : 1/4, 2 : 1/4) et le temps de chaque coup varie de ±10 %
//! (mêmes tirages dans les deux parties d'une paire).
//! Sortie : `notation<TAB>graine<TAB>score livre<TAB>score moteur` (1, 0,5, 0).
use std::sync::Mutex;
use std::time::Duration;

use linkx_bot::game::{Move, Position};
use linkx_bot::notation::{format_move, parse_move, parse_record};
use linkx_bot::search::Searcher;

fn rng(seed: u64, i: u64) -> f64 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ i.wrapping_mul(0xD1B5_4A32_D192_ED03);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}

fn play(start: &Position, first: Move, us: usize, ms: u64, seed: u64) -> f64 {
    let mut pos = *start;
    pos.play(first).unwrap();
    let mut ours = Searcher::new(20);
    let mut theirs = Searcher::new(20);
    theirs.options.book = false;
    let mut ply = 0u64;
    let mut replies = 0;
    while pos.outcome.is_none() {
        ply += 1;
        let t = (ms as f64 * (0.9 + 0.2 * rng(seed, ply))) as u64;
        let budget = Duration::from_millis(t);
        let mv = if pos.to_move == us {
            ours.search(&pos, budget, 64).unwrap().best
        } else {
            let rank = if replies < 2 {
                let u = rng(seed, 1000 + replies);
                if u < 0.5 {
                    0
                } else if u < 0.75 {
                    1
                } else {
                    2
                }
            } else {
                0
            };
            replies += 1;
            theirs.excluded.clear();
            let mut best = theirs.search(&pos, budget, 64).unwrap().best;
            for _ in 0..rank {
                theirs.excluded.push(best);
                match theirs.search(&pos, budget, 64) {
                    Some(r) => best = r.best,
                    None => break,
                }
            }
            theirs.excluded.clear();
            best
        };
        pos.play(mv).unwrap();
    }
    match pos.winner() {
        Some(w) if w == us => 1.0,
        Some(_) => 0.0,
        None => 0.5,
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |n: &str, d: &str| {
        a.iter()
            .position(|x| x == n)
            .map_or(d.to_string(), |i| a[i + 1].clone())
    };
    let ms: u64 = get("--ms", "3000").parse().unwrap();
    let pairs: u64 = get("--pairs", "16").parse().unwrap();
    let seed0: u64 = get("--seed0", "0").parse().unwrap();
    let threads: usize = get("--threads", "6").parse().unwrap();
    let mut jobs = Vec::new();
    for line in std::fs::read_to_string(&a[1]).unwrap().lines() {
        let Some((record, book)) = line.split_once('\t') else {
            continue;
        };
        let start = parse_record(record).unwrap();
        let book = parse_move(book.trim()).unwrap();
        // Coup du moteur seul : trois essais, le majoritaire.
        let mut tries: Vec<Move> = Vec::new();
        for _ in 0..3 {
            let mut s = Searcher::new(22);
            s.options.book = false;
            tries.push(
                s.search(&start, Duration::from_millis(ms), 64)
                    .unwrap()
                    .best,
            );
        }
        let live = *tries
            .iter()
            .max_by_key(|m| tries.iter().filter(|x| x == m).count())
            .unwrap();
        eprintln!(
            "{record:<50} livre {} moteur {} {}",
            format_move(book),
            format_move(live),
            if live == book {
                "(identique, écarté)"
            } else {
                ""
            }
        );
        if live != book {
            for s in 0..pairs {
                jobs.push((record.to_string(), start, book, live, seed0 + s));
            }
        }
    }
    let jobs = Mutex::new(jobs);
    let out = Mutex::new(());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let Some((record, start, book, live, seed)) = jobs.lock().unwrap().pop() else {
                        return;
                    };
                    let us = start.to_move;
                    let a = play(&start, book, us, ms, seed);
                    let b = play(&start, live, us, ms, seed);
                    let _g = out.lock().unwrap();
                    println!("{record}\t{seed}\t{a}\t{b}");
                }
            });
        }
    });
}
