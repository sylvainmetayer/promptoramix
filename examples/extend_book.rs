//! Prolonge le livre : pour chaque correction (`!` ou `=`, au moins deux coups) de `book_positions.txt`,
//! notre coup de livre, puis les meilleures réponses adverses ; chaque position
//! absente du livre reçoit une recherche longue, gardée si elle change le coup.
//!   cargo run --release --example extend_book -- <part> <parts> [secondes] [réponses] [fils]
//! Sortie : `notation<TAB>coup<TAB>score`, à donner à `book_test`.
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Duration;

use linkx_bot::game::Position;
use linkx_bot::notation::{format_move, parse_record};
use linkx_bot::search::{Searcher, book_lookup, in_book};

fn searcher() -> Searcher {
    let mut s = Searcher::new(22);
    s.options.book = false;
    s
}

fn main() {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .map(|x| x.parse().unwrap())
        .collect();
    let get = |i: usize, d: u64| a.get(i).copied().unwrap_or(d);
    let (part, parts, secs) = (get(0, 0), get(1, 1), get(2, 240));
    let (replies, threads) = (get(3, 3), get(4, 4));
    let text = include_str!("book_positions.txt");
    let bases: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let record = l.split(['!', '=']).next().unwrap().trim();
            (!l.starts_with('#') && !l.contains(['!', '=']) && !record.is_empty())
                .then(|| record.to_string())
        })
        .enumerate()
        .filter(|(i, _)| *i as u64 % parts == part)
        .map(|(_, r)| r)
        .collect();
    let mut seen = HashSet::new();
    let tried: HashSet<&str> = include_str!("deja_essayes.txt").lines().collect();
    let mut todo: Vec<(String, Position)> = Vec::new();
    for base in bases {
        let mut pos = parse_record(&base).unwrap();
        let ours = book_lookup(&pos).expect("position absente du livre");
        pos.play(ours).unwrap();
        if pos.outcome.is_some() {
            continue;
        }
        let mut s = searcher();
        for _ in 0..replies {
            let Some(r) = s.search(&pos, Duration::from_secs(3), 64) else {
                break;
            };
            s.excluded.push(r.best);
            let mut next = pos;
            next.play(r.best).unwrap();
            if next.outcome.is_none() && !in_book(&next) && seen.insert(next.key) {
                let record = format!("{base} {} {}", format_move(ours), format_move(r.best));
                if !tried.contains(record.as_str()) {
                    todo.push((record, next));
                }
            }
        }
    }
    eprintln!("{} positions", todo.len());
    let todo = Mutex::new(todo);
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let Some((record, pos)) = todo.lock().unwrap().pop() else {
                        return;
                    };
                    let live = searcher().search(&pos, Duration::from_secs(3), 64).unwrap();
                    let mut s = searcher();
                    s.options.soft_stop = 0;
                    let deep = s.search(&pos, Duration::from_secs(secs), 64).unwrap();
                    let (l, d) = (format_move(live.best), format_move(deep.best));
                    eprintln!("{record} : {l} {} -> {d} {}", live.score, deep.score);
                    if l != d && deep.score.abs() < 900_000 {
                        println!("{record}\t{d}\t{}", deep.score);
                    }
                }
            });
        }
    });
}
