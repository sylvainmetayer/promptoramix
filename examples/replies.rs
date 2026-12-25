//! Classe nos réponses à une position en les jouant jusqu'au bout : la recherche
//! seule note mal les ouvertures que l'on perd vague après vague.
//!   nice cargo run --release --example replies -- "4Tr21" --ms 300 --lines 1 --threads 3
//!   … -- "4Tr21" --ms 1500 --lines 4 --only "4Lr38 4Tr25"
//!
//! Chaque réponse légale (ou `--only`) joue `--lines` parties contre nous-mêmes,
//! livre coupé des deux côtés. L'adversaire y ouvre par son meilleur coup, puis par
//! son deuxième, etc. Les réponses qui tiennent contre ce meilleur coup sortent d'abord.
use std::sync::Mutex;
use std::time::Duration;

use linkx_bot::game::{Move, Position};
use linkx_bot::notation::{format_move, parse_move, parse_record};
use linkx_bot::search::Searcher;

struct Line {
    won: bool,
    plies: usize,
    record: String,
}

fn play_line(
    searchers: &mut [Searcher; 2],
    start: &Position,
    us: usize,
    tried: &mut Vec<Move>,
    budget: Duration,
) -> Option<Line> {
    let mut pos = *start;
    let mut moves = Vec::new();
    if pos.outcome.is_none() {
        let mut legal = Vec::new();
        pos.legal_moves(&mut legal);
        if legal.iter().all(|m| tried.contains(m)) {
            return None;
        }
        let s = &mut searchers[pos.to_move];
        s.excluded.clone_from(tried);
        let m = s.search(&pos, budget, 64)?.best;
        s.excluded.clear();
        tried.push(m);
        pos.play(m).unwrap();
        moves.push(m);
    }
    while pos.outcome.is_none() {
        let m = searchers[pos.to_move].search(&pos, budget, 64)?.best;
        pos.play(m).unwrap();
        moves.push(m);
    }
    Some(Line {
        won: pos.winner() == Some(us),
        plies: moves.len(),
        record: moves
            .iter()
            .map(|&m| format_move(m))
            .collect::<Vec<_>>()
            .join(" "),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |name: &str, d: &str| {
        args.iter()
            .position(|a| a == name)
            .map_or(d.to_string(), |i| args[i + 1].clone())
    };
    let record = args.get(1).expect("notation de la position attendue");
    let budget = Duration::from_millis(get("--ms", "300").parse().unwrap());
    let lines: usize = get("--lines", "1").parse().unwrap();
    let threads: usize = get("--threads", "3").parse().unwrap();
    let only = get("--only", "");

    let pos = parse_record(record).unwrap();
    let us = pos.to_move;
    let mut legal = Vec::new();
    pos.legal_moves(&mut legal);
    let replies: Vec<Move> = if only.is_empty() {
        legal
    } else {
        let wanted: Vec<Move> = only
            .split_whitespace()
            .map(|t| parse_move(t).unwrap())
            .collect();
        assert!(wanted.iter().all(|m| legal.contains(m)), "réponse illégale");
        wanted
    };

    let jobs = Mutex::new(replies);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut searchers = [Searcher::new(20), Searcher::new(20)];
                for s in &mut searchers {
                    s.options.book = false;
                }
                loop {
                    let Some(reply) = jobs.lock().unwrap().pop() else {
                        return;
                    };
                    let mut start = pos;
                    start.play(reply).unwrap();
                    let mut tried = Vec::new();
                    let played: Vec<Line> = (0..lines)
                        .map_while(|_| play_line(&mut searchers, &start, us, &mut tried, budget))
                        .collect();
                    results.lock().unwrap().push((reply, played));
                }
            });
        }
    });

    let mut results = results.into_inner().unwrap();
    // D'abord celles qui tiennent contre le meilleur coup adverse (première ligne) : les
    // autres gagnent parfois 15 parties sur 16 et perdent contre tout adversaire fort.
    results.sort_by_key(|(_, l)| {
        let won = l.iter().filter(|l| l.won).count();
        std::cmp::Reverse((
            l.first().is_some_and(|l| l.won),
            won,
            l.iter().map(|l| l.plies).sum::<usize>(),
        ))
    });
    for (reply, l) in &results {
        let won = l.iter().filter(|l| l.won).count();
        println!("{:<7} {won}/{}", format_move(*reply), l.len());
        for l in l {
            println!(
                "        {} {}",
                if l.won { "gagné" } else { "perdu" },
                l.record
            );
        }
    }
}
