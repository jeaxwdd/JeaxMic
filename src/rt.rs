//! Real-time priority for audio threads.
//!
//! Windows joins the Pro Audio class on the processing thread (cpal does the
//! same for WASAPI callbacks). Linux PulseAudio callbacks are ordinary
//! threads, and `audio_thread_priority` without its dbus feature reports
//! success while leaving them at SCHED_OTHER. Ask RealtimeKit from a helper
//! so a missing `rtkit` daemon cannot stall the callback that asked.

#[cfg(target_os = "linux")]
mod linux {
    use std::cell::Cell;
    use std::thread;

    struct Job {
        info: audio_thread_priority::RtPriorityThreadInfo,
        sample_rate: u32,
        on_error: Box<dyn FnOnce(String) + Send>,
    }

    fn sender() -> &'static crossbeam_channel::Sender<Job> {
        use std::sync::OnceLock;
        static SENDER: OnceLock<crossbeam_channel::Sender<Job>> = OnceLock::new();
        SENDER.get_or_init(|| {
            let (tx, rx) = crossbeam_channel::unbounded::<Job>();
            // Spawn owns the receiver. If the thread cannot start, that
            // receiver is dropped and later sends report the failure.
            // Dropping the handle detaches the helper; it runs until exit.
            drop(
                thread::Builder::new()
                    .name("jeaxmic-rt".into())
                    .spawn(move || {
                        while let Ok(job) = rx.recv() {
                            if let Err(error) = promote(job.info, job.sample_rate) {
                                (job.on_error)(error);
                            }
                        }
                    }),
            );
            tx
        })
    }

    fn promote(
        info: audio_thread_priority::RtPriorityThreadInfo,
        sample_rate: u32,
    ) -> Result<(), String> {
        // 10 ms, the period JeaxMic asks PulseAudio for.
        let frames = (sample_rate / 100).max(1);
        audio_thread_priority::promote_thread_to_real_time(info, frames, sample_rate)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// True when this thread already queued a request.
    fn already_requested() -> bool {
        thread_local! {
            static REQUESTED: Cell<bool> = const { Cell::new(false) };
        }
        REQUESTED.with(|requested| {
            let was = requested.get();
            requested.set(true);
            was
        })
    }

    pub fn request(sample_rate: u32, on_error: impl FnOnce(String) + Send + 'static) {
        if already_requested() {
            return;
        }
        let info = match audio_thread_priority::get_current_thread_info() {
            Ok(info) => info,
            Err(error) => {
                on_error(error.to_string());
                return;
            }
        };
        let job = Job {
            info,
            sample_rate,
            on_error: Box::new(on_error),
        };
        if let Err(crossbeam_channel::SendError(job)) = sender().send(job) {
            (job.on_error)("real-time helper stopped".into());
        }
    }
}

/// Ask for real-time priority and return without waiting for the answer.
#[inline]
pub(crate) fn request_current_thread(
    sample_rate: u32,
    on_error: impl FnOnce(String) + Send + 'static,
) {
    #[cfg(target_os = "linux")]
    linux::request(sample_rate, on_error);
    #[cfg(not(target_os = "linux"))]
    let _ = (sample_rate, on_error);
}

/// Same request for a stream callback, logged when RealtimeKit refuses it.
#[inline]
pub(crate) fn request_audio_thread(sample_rate: u32, what: &'static str) {
    request_current_thread(sample_rate, move |error| {
        crate::logfile::warn(format_args!(
            "{what} thread: real-time priority refused: {error}"
        ));
    });
}

/// Return freed memory to Windows. With `background`, also hand back pages that
/// are not in use now, such as the hidden window's. While the voice runs, ask
/// [`ram_has_room`] first: when RAM is full, pages still needed come back from disk.
pub(crate) fn release_memory(background: bool) {
    #[cfg(windows)]
    {
        use windows::Win32::System::Memory::{
            GetProcessHeap, HEAP_FLAGS, HeapCompact, HeapOptimizeResources, HeapSetInformation,
        };
        use windows::Win32::System::SystemServices::HEAP_OPTIMIZE_RESOURCES_INFORMATION;
        use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        let info = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
            Version: 1, // HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION
            Flags: 0,
        };
        // SAFETY: `info` outlives the call; the other calls take no pointers.
        unsafe {
            let _ = HeapSetInformation(
                None,
                HeapOptimizeResources,
                Some(std::ptr::from_ref(&info).cast()),
                size_of_val(&info),
            );
            if let Ok(heap) = GetProcessHeap() {
                HeapCompact(heap, HEAP_FLAGS(0));
            }
            if background {
                let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = background;
}

/// Whether pages handed back now stay in RAM (3 ms to fetch again) rather than
/// going to disk (hundreds of ms).
pub(crate) fn ram_has_room() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: `status` is ours and carries its size.
        unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok()
            && (1..80).contains(&status.dwMemoryLoad)
    }
    #[cfg(not(windows))]
    true
}

/// Millisecond waits while it lives. Windows otherwise rounds a 6 ms wait up
/// to its 15.6 ms tick, longer than a whole audio frame.
pub(crate) struct PreciseTimer;

impl PreciseTimer {
    pub(crate) fn new() -> Self {
        #[cfg(windows)]
        // SAFETY: no pointers; matched by the timeEndPeriod in Drop.
        unsafe {
            windows::Win32::Media::timeBeginPeriod(1);
        }
        Self
    }
}

impl Drop for PreciseTimer {
    fn drop(&mut self) {
        #[cfg(windows)]
        // SAFETY: matches the timeBeginPeriod in new.
        unsafe {
            windows::Win32::Media::timeEndPeriod(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn requesting_priority_is_a_no_op_off_linux() {
        request_audio_thread(48_000, "test");
        request_current_thread(48_000, |_| panic!("no real-time helper off Linux"));
    }

    /// `/proc/self/stat` field 41 (0-based index 38 after `comm`): scheduling
    /// policy. 0 is SCHED_OTHER, 1 is SCHED_FIFO, 2 is SCHED_RR.
    #[cfg(target_os = "linux")]
    fn scheduler_policy() -> i64 {
        let stat = std::fs::read_to_string("/proc/thread-self/stat").unwrap();
        let rest = stat.rsplit_once(')').unwrap().1;
        rest.split_whitespace().nth(38).unwrap().parse().unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn promotion_succeeds_only_when_the_policy_actually_changes() {
        let result = audio_thread_priority::promote_current_thread_to_real_time(480, 48_000);
        match result {
            Ok(handle) => {
                let policy = scheduler_policy();
                assert!(
                    policy == 1 || policy == 2,
                    "promotion reported success at policy {policy}"
                );
                let _ = audio_thread_priority::demote_current_thread_from_real_time(handle);
            }
            Err(error) => assert!(!error.to_string().is_empty(), "{error}"),
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn each_audio_thread_asks_once_without_waiting_for_the_reply() {
        use std::sync::mpsc;
        use std::time::{Duration, Instant};

        // A fresh thread: the test runner reuses threads, and a request sticks
        // to the thread that made it.
        let report = std::thread::spawn(|| {
            let (tx, rx) = mpsc::channel();
            let start = Instant::now();
            request_current_thread(48_000, move |error| {
                let name = std::thread::current().name().map(str::to_owned);
                let _ = tx.send((name, error));
            });
            let elapsed = start.elapsed();
            request_current_thread(48_000, |_| panic!("a thread asks only once"));
            (elapsed, rx)
        })
        .join()
        .unwrap();
        let (elapsed, rx) = report;
        assert!(
            elapsed < Duration::from_millis(500),
            "the caller waited for promotion: {elapsed:?}"
        );
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok((name, error)) => {
                assert_eq!(name.as_deref(), Some("jeaxmic-rt"));
                assert!(!error.is_empty(), "{error}");
                assert!(
                    rx.recv_timeout(Duration::from_millis(200)).is_err(),
                    "a second ask on the same thread must not run"
                );
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(error) => panic!("{error}"),
        }
    }
}
