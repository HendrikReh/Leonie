//! A single pending immutable snapshot per owner. The mutex only protects
//! publication and acknowledgements, never serialization or filesystem I/O.
use super::{
    record::Data,
    storage::{Problem, Unit},
};
use std::{
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const RETRY: Duration = Duration::from_secs(2);
#[derive(Debug)]
struct Queue {
    latest: Arc<Data>,
    serial: u64,
    acknowledged: u64,
    retry: Option<Instant>,
    stopping: bool,
    #[cfg(test)]
    attempts: usize,
}

type Shared = Arc<(Mutex<Queue>, Condvar)>;

#[derive(Debug)]
pub(super) struct Worker {
    shared: Shared,
    task: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn new(mut unit: Unit) -> Result<Self, Problem> {
        let mut failing = false;
        Self::spawn(unit.record.data.clone(), move |data| {
            use super::diagnostics::Event;
            let result = unit.commit(data);
            if failing != result.is_err() {
                failing = result.is_err();
                unit.diagnostic(if failing {
                    Event::WriteFailed
                } else {
                    Event::Recovered
                });
            }
            result
        })
    }

    fn spawn(
        initial: Data,
        mut commit: impl FnMut(Data) -> Result<(), Problem> + Send + 'static,
    ) -> Result<Self, Problem> {
        let shared = Arc::new((
            Mutex::new(Queue {
                latest: Arc::new(initial),
                serial: 0,
                acknowledged: 0,
                retry: None,
                stopping: false,
                #[cfg(test)]
                attempts: 0,
            }),
            Condvar::new(),
        ));
        let thread_state = shared.clone();
        let task = thread::Builder::new()
            .name("profile-writer".into())
            .spawn(move || {
                let (mutex, wake) = &*thread_state;
                let mut queue = mutex.lock().unwrap();
                loop {
                    if queue.acknowledged == queue.serial {
                        if queue.stopping {
                            break;
                        }
                        queue = wake.wait(queue).unwrap();
                        continue;
                    }
                    if !queue.stopping
                        && let Some(until) = queue.retry
                        && until > Instant::now()
                    {
                        queue = wake
                            .wait_timeout(queue, until.saturating_duration_since(Instant::now()))
                            .unwrap()
                            .0;
                        continue;
                    }
                    let revision = queue.serial;
                    let final_try = queue.stopping;
                    let snapshot = queue.latest.clone();
                    #[cfg(test)]
                    {
                        queue.attempts += 1;
                    }
                    drop(queue);
                    let result = commit((*snapshot).clone());
                    queue = mutex.lock().unwrap();
                    if result.is_ok() {
                        queue.acknowledged = revision;
                        queue.retry = None;
                    } else {
                        queue.retry = Some(Instant::now() + RETRY);
                    }
                    wake.notify_all();
                    if final_try && revision == queue.serial {
                        break;
                    }
                }
            })?;
        Ok(Self {
            shared,
            task: Some(task),
        })
    }

    pub fn submit(&self, data: Data) {
        let (mutex, wake) = &*self.shared;
        let mut q = mutex.lock().unwrap();
        if !q.stopping && *q.latest != data {
            q.serial += 1;
            q.latest = Arc::new(data);
            wake.notify_one();
        }
    }

    pub fn failed(&self) -> bool {
        self.shared.0.lock().unwrap().retry.is_some()
            || self.task.as_ref().is_some_and(JoinHandle::is_finished)
    }

    // Only tests and the graphical driver wait for a disk assertion.
    #[cfg(any(test, feature = "playtest"))]
    pub fn wait(&self) {
        let (mutex, wake) = &*self.shared;
        let guard = mutex.lock().unwrap();
        let (q, timeout) = wake
            .wait_timeout_while(guard, Duration::from_secs(30), |q| {
                q.serial != q.acknowledged && q.retry.is_none() && !q.stopping
            })
            .unwrap();
        assert!(
            !timeout.timed_out() || q.serial == q.acknowledged,
            "save did not settle"
        );
    }

    pub fn shutdown(&mut self) {
        if let Some(task) = self.task.take() {
            self.shared.0.lock().unwrap().stopping = true;
            self.shared.1.notify_all();
            if task.join().is_err() || self.failed() {
                eprintln!("Speichern beim Beenden fehlgeschlagen.");
            }
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Profiles, record::Id};
    use std::sync::mpsc;

    #[test]
    fn slow_writer_never_blocks_switch_or_acknowledges_a_newer_edit() {
        let mut p = Profiles::default();
        let (entered, seen) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let mut writer = Worker::spawn(p.snapshot(Id::First), move |d| {
            entered.send(d).unwrap();
            gate.recv_timeout(Duration::from_secs(15)).unwrap();
            Ok(())
        })
        .unwrap();
        p.preferences[0].tips = false;
        writer.submit(p.snapshot(Id::First));
        seen.recv_timeout(Duration::from_secs(10)).unwrap();
        let other = Worker::spawn(p.snapshot(Id::Second), |_| Ok(())).unwrap();
        p.active = 1;
        p.slots[1].late = false;
        other.submit(p.snapshot(Id::Second));
        other.wait();
        assert_eq!(other.shared.0.lock().unwrap().acknowledged, 1);
        for i in 1..=100 {
            p.preferences[0].look_speed = i;
            writer.submit(p.snapshot(Id::First));
        }
        assert_eq!(writer.shared.0.lock().unwrap().acknowledged, 0);
        release.send(()).unwrap();
        assert_eq!(
            seen.recv_timeout(Duration::from_secs(10)).unwrap(),
            p.snapshot(Id::First)
        );
        assert_eq!(writer.shared.0.lock().unwrap().acknowledged, 1);
        release.send(()).unwrap();
        writer.shutdown();
        let q = writer.shared.0.lock().unwrap();
        assert_eq!(q.attempts, 2);
        assert_eq!(q.acknowledged, 101);
    }
}
