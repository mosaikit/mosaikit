//! Run without interface (`--headless` or `MOSAIKIT_HEADLESS=1`): no icon, no splash window, no message box.
//! It is meant for a Windows service (session 0, no desktop), a container or a terminal session: the
//! errors go to the log and to the exit code, and a stop request (Ctrl+C, Ctrl+Break, service stop, logoff,
//! shutdown; `SIGTERM` outside Windows) stops the kernel, the database and then the sidecars, as "Quit" does.

#![allow(unsafe_code)] // Win32 API: console control handler

use std::sync::atomic::{AtomicBool, Ordering};

use std::sync::mpsc::Receiver;
use std::sync::{Mutex, OnceLock};

use crate::{App, Status};

static ACTIVE: AtomicBool = AtomicBool::new(false);
/// The orderly stop is complete (the console handler of Windows waits for it before it lets the process go).
static DONE: AtomicBool = AtomicBool::new(false);
static STOP: OnceLock<Mutex<Option<tokio::sync::oneshot::Sender<()>>>> = OnceLock::new();

/// Was the program started without interface?
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Whether a text of an environment variable means "yes".
fn truthy(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

/// Turns the mode on when asked by the flag or by `MOSAIKIT_HEADLESS`; returns whether it is on.
pub fn init(flag: bool) -> bool {
    let on = flag || std::env::var("MOSAIKIT_HEADLESS").is_ok_and(|v| truthy(&v));
    ACTIVE.store(on, Ordering::Relaxed);
    on
}

/// Sends the stop signal once (more requests are ignored).
fn request_stop() {
    if let Some(tx) = STOP.get().and_then(|m| m.lock().ok().and_then(|mut s| s.take())) {
        tracing::info!("stop requested");
        let _ = tx.send(());
    }
}

/// Follows the state of the server until it ends; returns the exit code (0 after a clean stop).
pub fn drive(status: Receiver<Status>, mut on_ready: impl FnMut()) -> i32 {
    for s in status {
        match s {
            Status::Progress(p) => tracing::info!("start: {p}"),
            Status::Ready => {
                tracing::info!("ready");
                on_ready();
            }
            Status::Failed(e) => {
                tracing::error!("{e}");
                eprintln!("{e}");
                return 1;
            }
            Status::Stopped(None) => return 0,
            Status::Stopped(Some(e)) => {
                tracing::error!("stopped with an error: {e}");
                eprintln!("{e}");
                return 1;
            }
        }
    }
    // the server thread ended without a final state
    1
}

#[cfg(windows)]
mod os {
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::System::Console::{AllocConsole, SetConsoleCtrlHandler};

    /// Ctrl+C, Ctrl+Break, closing the console, logoff and shutdown: the same orderly stop. A system that is
    /// shutting down waits for the handler to return, so it returns when the stop is complete (at most 30 s).
    unsafe extern "system" fn on_control(_kind: u32) -> i32 {
        super::request_stop();
        let end = Instant::now() + Duration::from_secs(30);
        while !super::DONE.load(Ordering::Relaxed) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
        1
    }

    pub fn install() {
        // SAFETY: Win32 calls without pointers except the handler, a function that lives as long as the process.
        // The program has no console of its own (windows subsystem): a service has none either, and only a
        // process with a console receives the control events. If one exists already, AllocConsole just fails.
        unsafe {
            let console = AllocConsole();
            let handler = SetConsoleCtrlHandler(Some(on_control), 1);
            tracing::info!("console control handler: console {console}, handler {handler}");
        }
    }
}

#[cfg(not(windows))]
mod os {
    pub fn install() {
        let _ = std::thread::spawn(|| {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
                return;
            };
            rt.block_on(async {
                #[cfg(unix)]
                {
                    use tokio::signal::unix::{signal, SignalKind};
                    match signal(SignalKind::terminate()) {
                        Ok(mut term) => {
                            tokio::select! {
                                _ = tokio::signal::ctrl_c() => {}
                                _ = term.recv() => {}
                            }
                        }
                        Err(_) => {
                            let _ = tokio::signal::ctrl_c().await;
                        }
                    }
                }
                #[cfg(not(unix))]
                let _ = tokio::signal::ctrl_c().await;
            });
            super::request_stop();
        });
    }
}

/// The main thread of the program in headless mode: waits for the server and for a stop request.
pub fn run(app: &App, stop: tokio::sync::oneshot::Sender<()>, status: Receiver<Status>) -> i32 {
    let _ = STOP.set(Mutex::new(Some(stop)));
    os::install();
    let code = drive(status, || {
        if app.open_browser && !is_active() {
            mosaikit_server::open_browser(&app.app_url);
        }
    });
    DONE.store(true, Ordering::Relaxed);
    code
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn run(states: Vec<Status>) -> (i32, usize) {
        let (tx, rx) = mpsc::channel();
        for s in states {
            tx.send(s).unwrap();
        }
        drop(tx);
        let mut ready = 0;
        let code = drive(rx, || ready += 1);
        (code, ready)
    }

    #[test]
    fn a_clean_stop_exits_with_zero() {
        assert_eq!(run(vec![Status::Progress("db".into()), Status::Ready, Status::Stopped(None)]), (0, 1));
    }

    #[test]
    fn a_failed_start_exits_with_one_and_shows_nothing() {
        assert_eq!(run(vec![Status::Failed("port in use".into())]), (1, 0));
    }

    #[test]
    fn a_stop_with_an_error_exits_with_one() {
        assert_eq!(run(vec![Status::Ready, Status::Stopped(Some("x".into()))]), (1, 1));
    }

    #[test]
    fn a_server_that_ends_without_a_state_is_a_failure() {
        assert_eq!(run(vec![Status::Ready]).0, 1);
    }

    #[test]
    fn the_variable_accepts_the_usual_yes() {
        assert!(truthy("1") && truthy("TRUE") && truthy(" on "));
        assert!(!truthy("0") && !truthy("") && !truthy("no"));
    }
}
