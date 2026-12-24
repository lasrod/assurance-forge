//! Every element of the samples named, or of all of them, changed and
//! changed back (step 3 of the rebuild plan): what broke, by sample.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use af_rebuild::changes::{Changed, change_each};

const THREADS: usize = 8;

fn main() {
    let asked: Vec<String> = std::env::args().skip(1).collect();
    for sample in af_rebuild::SAMPLES
        .iter()
        .filter(|sample| asked.is_empty() || asked.iter().any(|asked| asked == *sample))
    {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/sacm")
            .join(sample);
        let case = match std::fs::read(&path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| af_rebuild::read(&bytes))
        {
            Ok(case) => case,
            Err(error) => {
                eprintln!("{sample}: {error}");
                std::process::exit(1);
            }
        };
        let started = std::time::Instant::now();
        let next = AtomicUsize::new(0);
        let parts = THREADS * 4;
        let done: Vec<Changed> = std::thread::scope(|scope| {
            let workers: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        let mut done = Vec::new();
                        loop {
                            let part = next.fetch_add(1, Ordering::Relaxed);
                            if part >= parts {
                                return done;
                            }
                            done.push(change_each(&case, part, parts));
                        }
                    })
                })
                .collect();
            workers
                .into_iter()
                .flat_map(|worker| {
                    worker
                        .join()
                        .unwrap_or_else(|error| std::panic::resume_unwind(error))
                })
                .collect()
        });
        let changed = Changed::together(done);
        println!(
            "## {sample} {:.1}s made {:?} refused {:?} one way {:?}",
            started.elapsed().as_secs_f32(),
            changed.made,
            changed.refused,
            changed.one_way
        );
        for broken in &changed.broken {
            for what in &broken.what {
                println!(
                    "{sample}\t{}\t{:?}\t{}\t{what}",
                    broken.edit, broken.held, broken.on
                );
            }
        }
    }
}
