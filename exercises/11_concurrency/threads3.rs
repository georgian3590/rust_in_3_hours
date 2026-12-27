//! # threads3 — A tiny thread pool ★
//!
//! Build a fixed-size thread pool, the same design as the final project of
//! *The Rust Book*:
//!
//! - `ThreadPool::new(n)` spawns `n` worker threads up front (panics if `n == 0`).
//! - `execute(f)` boxes the closure into a `Job` and sends it down an
//!   `mpsc` channel. It never blocks waiting for a job to run.
//! - All workers pull jobs from the SAME receiver. `Receiver` is not `Clone`
//!   and not `Sync`, so share it as `Arc<Mutex<Receiver<Job>>>`: a worker
//!   locks, takes ONE job, **releases the lock**, then runs the job.
//! - **Graceful shutdown** in `Drop`: drop the `Sender` first (so each worker's
//!   `recv()` returns `Err` once the queue is drained), then `join` every
//!   worker. Jobs already queued still run to completion.
//!
//! Why `Box<dyn FnOnce() + Send + 'static>`? Every closure has its own
//! anonymous type, so to put different closures in one channel we erase the
//! type behind a pointer (`dyn`). `FnOnce` because a job runs exactly once and
//! may consume its captures; `Send` because it crosses to a worker thread;
//! `'static` because the pool can't know when it will run, so it can't borrow
//! from the caller.
//!
//! The `sender` is an `Option` so that `Drop` can `take()` it and drop it
//! *before* joining. You may add fields and private helpers, but keep the
//! public API.
//!
//! Watch out: `while let Ok(job) = rx.lock().unwrap().recv() { job() }` keeps
//! the `MutexGuard` alive for the whole loop body, so only one job runs at a
//! time. One test checks that jobs genuinely run in parallel.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// A unit of work: any closure that can run once on another thread.
type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    /// Create a pool with `size` worker threads, all waiting for jobs.
    ///
    /// Panics if `size == 0`. e.g. ThreadPool::new(4).size() == 4
    pub fn new(size: usize) -> ThreadPool {
        todo!()
    }

    /// Number of worker threads.
    ///
    /// e.g. ThreadPool::new(3).size() == 3
    pub fn size(&self) -> usize {
        todo!()
    }

    /// Queue `f` to run on some worker thread.
    ///
    /// e.g. pool.execute(move || tx.send(42).unwrap());
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        todo!()
    }
}

impl Drop for ThreadPool {
    /// Graceful shutdown: close the queue, let workers drain it, join them all.
    ///
    /// e.g. after `drop(pool)`, every job passed to `execute` has finished.
    fn drop(&mut self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::Condvar;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn reports_its_size() {
        assert_eq!(ThreadPool::new(1).size(), 1);
        assert_eq!(ThreadPool::new(4).size(), 4);
    }

    #[test]
    #[should_panic]
    fn zero_threads_is_rejected() {
        let _ = ThreadPool::new(0);
    }

    #[test]
    fn drop_waits_for_every_queued_job() {
        let counter = Arc::new(AtomicUsize::new(0));
        let pool = ThreadPool::new(3);
        for _ in 0..200 {
            let counter = Arc::clone(&counter);
            pool.execute(move || {
                counter.fetch_add(1, Ordering::Relaxed);
            });
        }
        drop(pool); // must block until all 200 jobs have run
        assert_eq!(counter.load(Ordering::Relaxed), 200);
    }

    #[test]
    fn slow_jobs_still_finish_before_drop_returns() {
        let counter = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(2);
            for _ in 0..6 {
                let counter = Arc::clone(&counter);
                pool.execute(move || {
                    thread::sleep(Duration::from_millis(2));
                    counter.fetch_add(1, Ordering::SeqCst);
                });
            }
        } // pool dropped here
        assert_eq!(counter.load(Ordering::SeqCst), 6);
    }

    #[test]
    fn jobs_can_send_results_back() {
        let (tx, rx) = mpsc::channel();
        let pool = ThreadPool::new(4);
        for i in 0..20u64 {
            let tx = tx.clone();
            pool.execute(move || tx.send(i * i).unwrap());
        }
        drop(tx);
        drop(pool);
        let mut results: Vec<u64> = rx.iter().collect();
        results.sort_unstable();
        assert_eq!(results, (0..20u64).map(|i| i * i).collect::<Vec<_>>());
    }

    #[test]
    fn jobs_run_in_parallel_on_distinct_threads() {
        // Four jobs that each wait until all four have started. With a correct
        // pool of 4 this completes immediately. If jobs are serialised (e.g. a
        // lock held while running a job), each one gives up after a timeout and
        // reports failure instead of hanging forever.
        const N: usize = 4;
        let pool = ThreadPool::new(N);
        let gate = Arc::new((Mutex::new(0usize), Condvar::new()));
        let (tx, rx) = mpsc::channel();
        for _ in 0..N {
            let gate = Arc::clone(&gate);
            let tx = tx.clone();
            pool.execute(move || {
                let (lock, cvar) = &*gate;
                let mut started = lock.lock().unwrap();
                *started += 1;
                cvar.notify_all();
                let (started, _) = cvar
                    .wait_timeout_while(started, Duration::from_millis(500), |s| *s < N)
                    .unwrap();
                let all_met = *started == N;
                tx.send((thread::current().id(), all_met)).unwrap();
            });
        }
        drop(tx);
        drop(pool);
        let reports: Vec<_> = rx.iter().collect();
        assert_eq!(reports.len(), N);
        assert!(
            reports.iter().all(|&(_, met)| met),
            "jobs did not run concurrently: is the Mutex guard held while a job runs?"
        );
        let ids: HashSet<_> = reports.iter().map(|&(id, _)| id).collect();
        assert_eq!(ids.len(), N, "each job should have run on a different worker");
        assert!(!ids.contains(&thread::current().id()), "jobs must not run on the caller's thread");
    }

    #[test]
    fn pool_can_be_reused_for_many_batches() {
        let pool = ThreadPool::new(2);
        let total = Arc::new(AtomicUsize::new(0));
        for batch in 0..5 {
            let (tx, rx) = mpsc::channel();
            for i in 0..10 {
                let tx = tx.clone();
                let total = Arc::clone(&total);
                pool.execute(move || {
                    total.fetch_add(1, Ordering::Relaxed);
                    tx.send(batch * 10 + i).unwrap();
                });
            }
            drop(tx);
            let mut got: Vec<usize> = rx.iter().collect(); // waits for this batch only
            got.sort_unstable();
            assert_eq!(got, (batch * 10..batch * 10 + 10).collect::<Vec<_>>());
        }
        drop(pool);
        assert_eq!(total.load(Ordering::Relaxed), 50);
    }
}
