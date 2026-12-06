//! Smoke tests for the interactive terminal UI.
//!
//! The CLI decides how to render based on whether stdout is a terminal, so
//! these tests run it inside a real pseudo-terminal (ConPTY on Windows,
//! openpty elsewhere) and assert on what the user would actually see.

use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(90);

struct Session {
    child: Box<dyn Child + Send + Sync>,
    writer: Box<dyn Write + Send>,
    output: Receiver<String>,
    seen: String,
    _master: Box<dyn MasterPty + Send>,
    _root: tempfile::TempDir,
}

impl Session {
    fn spawn(args: &[&str]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let pty = native_pty_system()
            .openpty(PtySize {
                rows: 40,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("open a pty");
        let mut command = CommandBuilder::new(env!("CARGO_BIN_EXE_hatboo"));
        command.args(args);
        command.env("HATBOO_PATH_ROOT", root.path());
        command.env("HATBOO_DISABLE_KEYRING", "1");
        command.env("HATBOO_TELEMETRY_OFF", "1");
        command.env("NO_COLOR", "1");
        // Skip first-run onboarding (it only runs when no config exists) so
        // the interactive test reaches the prompt.
        let config_dir = root.path().join("config");
        std::fs::create_dir_all(&config_dir).unwrap();
        std::fs::write(
            config_dir.join("config.yaml"),
            "GOOSE_PROVIDER: openai\nGOOSE_MODEL: gpt-4o\n",
        )
        .unwrap();
        command.env("HATBOO_PROVIDER", "openai");
        command.env("HATBOO_MODEL", "gpt-4o");
        let child = pty.slave.spawn_command(command).expect("spawn hatboo");
        drop(pty.slave);

        let mut reader = pty.master.try_clone_reader().expect("clone the pty reader");
        let writer = pty.master.take_writer().expect("take the pty writer");
        let (tx, output) = channel();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        if tx
                            .send(String::from_utf8_lossy(&buffer[..read]).into_owned())
                            .is_err()
                        {
                            break;
                        }
                    }
                }
            }
        });

        Self {
            child,
            writer,
            output,
            seen: String::new(),
            _master: pty.master,
            _root: root,
        }
    }

    fn send(&mut self, text: &str) {
        self.writer.write_all(text.as_bytes()).unwrap();
        self.writer.flush().unwrap();
    }

    /// Records a chunk and answers terminal queries the app blocks on.
    /// `console` asks for the cursor position with `ESC [ 6 n` and waits for
    /// `ESC [ row ; col R`; a bare PTY never replies on its own.
    fn absorb(&mut self, chunk: String) {
        let queries = chunk.matches("\u{1b}[6n").count();
        self.seen.push_str(&chunk);
        for _ in 0..queries {
            self.send("\u{1b}[1;1R");
        }
    }

    /// Waits for any output and returns it, failing on timeout.
    fn read_some(&mut self) -> String {
        match self.output.recv_timeout(TIMEOUT) {
            Ok(chunk) => {
                self.absorb(chunk.clone());
                chunk
            }
            Err(error) => panic!("no output from hatboo: {error}; seen:\n{}", self.seen),
        }
    }

    /// Accumulates PTY output until `needle` appears or the timeout expires.
    fn expect(&mut self, needle: &str) {
        let deadline = Instant::now() + TIMEOUT;
        while !self.seen.contains(needle) {
            let left = deadline
                .checked_duration_since(Instant::now())
                .unwrap_or_default();
            assert!(
                !left.is_zero(),
                "timed out waiting for {needle:?} in:\n{}",
                self.seen
            );
            if let Ok(chunk) = self.output.recv_timeout(left) {
                self.absorb(chunk);
            }
        }
    }

    fn wait(&mut self) {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert_eq!(
                    status.exit_code(),
                    0,
                    "hatboo exited with {status}:\n{}",
                    self.seen
                );
                return;
            }
            // Keep answering terminal queries while the app shuts down.
            while let Ok(chunk) = self.output.try_recv() {
                self.absorb(chunk);
            }
            assert!(
                Instant::now() < deadline,
                "hatboo did not exit:\n{}",
                self.seen
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

#[test]
fn help_renders_in_a_terminal() {
    let mut session = Session::spawn(&["--help"]);
    session.expect("Usage");
    session.wait();
    assert!(session.seen.contains("Hatboo"));
}

#[test]
fn interactive_session_starts_and_exits() {
    let mut session = Session::spawn(&[]);
    // The prompt only accepts input once the session has rendered it.
    session.expect("Enter to send");
    session.send("/exit\r");
    session.wait();
}
