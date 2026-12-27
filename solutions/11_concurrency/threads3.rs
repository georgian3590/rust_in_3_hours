//! # threads3 — A tiny thread pool ★
//!
//! Reference solution.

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
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a thread pool needs at least one worker");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || worker_loop(&receiver))
            })
            .collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    pub fn size(&self) -> usize {
        self.workers.len()
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender
            .as_ref()
            .expect("sender only disappears during drop")
            .send(Box::new(f))
            .expect("workers outlive the pool's sender");
    }
}

fn worker_loop(receiver: &Mutex<Receiver<Job>>) {
    loop {
        // The guard is a temporary of this `let` statement, so the lock is
        // released at the `;`, BEFORE the job runs. Other workers can pick up
        // jobs while this one is busy.
        let message = receiver.lock().unwrap().recv();
        match message {
            Ok(job) => job(),
            // Every Sender is gone and the queue is drained: shut down.
            Err(_) => break,
        }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // 1. Close the channel. Workers finish the queued jobs, then recv() fails.
        drop(self.sender.take());
        // 2. Wait for every worker to exit. (If a job panicked, its worker
        //    thread died with it; we ignore that here rather than panicking
        //    inside Drop, which would abort if we're already unwinding.)
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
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
