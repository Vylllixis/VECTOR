//! Régularité d'une boucle à 1 000 Hz quand tout le processeur est occupé. N'utilise ni manette ni pilote.
//! Usage : `cargo run --release -p vector-engine --example cadence [secondes]`. Sature le PC pendant l'essai.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use vector_core::stats::Summary;
use vector_engine::win::{raise_thread_priority, Ticker};
use windows_sys::Win32::System::Threading::*;

fn priority(p: THREAD_PRIORITY) {
    // SAFETY: pseudo-handle du fil courant.
    unsafe { SetThreadPriority(GetCurrentThread(), p) };
}

fn measure(name: &str, seconds: u64, setup: fn()) {
    let run = move || {
        setup();
        let (ticker, period) = (Ticker::default(), Duration::from_millis(1));
        let (mut gaps, end) = (Vec::new(), Instant::now() + Duration::from_secs(seconds));
        let mut previous = Instant::now();
        while previous < end {
            ticker.wait(period);
            let now = Instant::now();
            gaps.push((now - previous).as_secs_f64() * 1e6);
            previous = now;
        }
        gaps
    };
    let gaps = std::thread::spawn(run).join().expect("fil de mesure");
    let late = gaps.iter().filter(|g| **g > 5000.0).count();
    if let Some(s) = Summary::of(gaps.iter().copied()) {
        println!(
            "  {name:<28} médiane {:>6.0} µs, P99 {:>6.0} µs, maximum {:>7.0} µs, trous de plus de 5 ms : {late}",
            s.median, s.p99, s.max
        );
    }
}

fn main() {
    let seconds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    for (name, load) in [
        ("Processeur libre", None),
        ("Saturé, priorité normale", Some(THREAD_PRIORITY_NORMAL)),
        (
            "Saturé, priorité relevée",
            Some(THREAD_PRIORITY_ABOVE_NORMAL),
        ),
    ] {
        println!("{name} ({cores} cœurs logiques)");
        let stop = Arc::new(AtomicBool::new(false));
        let busy: Vec<_> = (0..load.map_or(0, |_| cores * 2))
            .map(|_| {
                let (stop, load) = (stop.clone(), load.unwrap_or(THREAD_PRIORITY_NORMAL));
                std::thread::spawn(move || {
                    priority(load);
                    let mut x = 1u64;
                    while !stop.load(Ordering::Relaxed) {
                        x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005));
                    }
                })
            })
            .collect();
        // Dès le deuxième groupe, le réglage du minuteur posé par « VECTOR » vaut pour tout le processus.
        measure("priorité normale", seconds, || {});
        measure("priorité relevée", seconds, || {
            raise_thread_priority();
            priority(THREAD_PRIORITY_ABOVE_NORMAL);
        });
        measure("VECTOR", seconds, raise_thread_priority);
        stop.store(true, Ordering::Relaxed);
        for b in busy {
            let _ = b.join();
        }
    }
}
