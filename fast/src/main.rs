//! `antimony-fast FILE...` compares what the fast path writes with reference
//! files; `--print FILE` shows it; `--time FILE...` measures it. With
//! `--from-sbml` before these, the same from SBML to Antimony.

use antimony_fast::Model;
use std::collections::BTreeMap;
use std::time::Instant;

const HEADER: &[u8] = b"<!-- Created by libAntimony version v3.3.0 with libSBML version 5.21.2. -->";

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

fn whole(text: antimony_fast::split::Pieces) -> Vec<u8> {
    let mut text = text.join();
    text.pop();
    text
}

type Load = fn(&mut Model, &[u8]) -> Result<(), &'static str>;
type Write = fn(&Model, Vec<u8>) -> Result<Vec<u8>, &'static str>;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let from_sbml = args.first().is_some_and(|a| a == "--from-sbml");
    let (load, write): (Load, Write) = if from_sbml {
        args.remove(0);
        (Model::load_sbml, |m, o| Ok(whole(m.antimony(b"// Created by libAntimony v3.3.0\n", o))))
    } else {
        (Model::load, |m, o| m.sbml(HEADER, o).map(whole))
    };
    if let Ok(n) = std::env::var("SPLIT") {
        antimony_fast::split::PART.store(n.parse().unwrap(), std::sync::atomic::Ordering::Relaxed);
    }
    let mut m = Model::default();
    match args.first().map(|s| &s[..]) {
        Some("--print") => {
            let r = load(&mut m, &std::fs::read(&args[1]).unwrap()).and_then(|_| write(&m, Vec::new()));
            match r {
                Ok(x) => print!("{}", String::from_utf8(x).unwrap()),
                Err(e) => eprintln!("declined at {e} near byte {}", m.pos),
            }
        }
        Some("--time") => {
            let seconds = std::env::var("LOOP").map_or(0.5, |s| s.parse().unwrap());
            for f in &args[1..] {
                let text = std::fs::read(f).unwrap();
                let (mut reading, mut writing) = (f64::MAX, f64::MAX);
                let mut out = Vec::new();
                let start = Instant::now();
                let mut n = 0;
                while n < 5 || start.elapsed().as_secs_f64() < seconds {
                    let t = Instant::now();
                    if let Err(e) = load(&mut m, &text) {
                        println!("{f}: declined at {e}");
                        break;
                    }
                    reading = reading.min(t.elapsed().as_secs_f64());
                    out.clear();
                    let t = Instant::now();
                    out = write(&m, out).unwrap();
                    writing = writing.min(t.elapsed().as_secs_f64());
                    n += 1;
                }
                println!("{:9.2} us load {:9.2} us write  {} -> {}  {f}", reading * 1e6, writing * 1e6, text.len(), out.len());
            }
        }
        // Lines of `input<TAB>reference`, with `-` for a model that must fail.
        Some("--check") => {
            let list = std::fs::read_to_string(&args[1]).unwrap();
            let (mut same, mut total, mut bad) = (0, 0, 0);
            let mut why: BTreeMap<&str, (usize, String)> = BTreeMap::new();
            for l in list.lines() {
                let (f, reference) = l.split_once('\t').unwrap();
                total += 1;
                match load(&mut m, &std::fs::read(f).unwrap()).and_then(|_| write(&m, Vec::new())) {
                    Err(e) => {
                        let w = why.entry(e).or_insert((0, String::new()));
                        w.0 += 1;
                        w.1 = f.rsplit('/').next().unwrap().to_string();
                    }
                    Ok(_) if reference == "-" => {
                        bad += 1;
                        println!("ACCEPTED {f}");
                    }
                    Ok(x) => {
                        let want = std::fs::read(reference).unwrap();
                        if x == want {
                            same += 1;
                        } else {
                            bad += 1;
                            let (a, b) = (String::from_utf8_lossy(&x), String::from_utf8_lossy(&want));
                            let d = a.lines().zip(b.lines()).position(|(a, b)| a != b).unwrap_or(0);
                            println!("DIFFERS {f}:{d}\n  - {}\n  + {}", b.lines().nth(d).unwrap_or(""), a.lines().nth(d).unwrap_or(""));
                        }
                    }
                }
            }
            let mut why: Vec<_> = why.into_iter().collect();
            why.sort_by_key(|w| std::cmp::Reverse(w.1 .0));
            for (e, (n, f)) in why.iter().take(40) {
                println!("{n:5} declined at {e}  e.g. {f}");
            }
            if let Some(at) = args.get(2) {
                // Where the models are that decline there.
                for l in list.lines() {
                    let f = l.split_once('\t').unwrap().0;
                    let text = std::fs::read(f).unwrap();
                    if load(&mut m, &text) == Err(leak(at)) {
                        let p = m.pos.min(text.len());
                        let from = text[..p.saturating_sub(1)].iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
                        let line = text[from..].split(|c| *c == b'\n').next().unwrap();
                        println!("{}: {}", f.rsplit('/').next().unwrap(), String::from_utf8_lossy(&line[..line.len().min(150)]));
                    }
                }
            }
            println!("{same} of {total} identical, {bad} wrong");
            std::process::exit((bad > 0) as i32);
        }
        _ => eprintln!("usage: antimony-fast [--from-sbml] --check LIST | --print FILE | --time FILE..."),
    }
}
