use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};

pub struct Native {
    child: Child,
    input: Option<ChildStdin>,
    output: mpsc::Receiver<String>,
}
impl Native {
    pub fn new(root: &Path) -> Self {
        let mut child = Command::new("python")
            .args([
                "scripts/probe_external_raw.py",
                "--session",
                root.to_str().unwrap(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let input = child.stdin.take();
        let output = child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                if tx.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            output: rx,
        }
    }
    pub fn request(&mut self, command: Value) -> Value {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{command}").unwrap();
        input.flush().unwrap();
        let line = self
            .output
            .recv_timeout(Duration::from_secs(60))
            .expect("native response deadline");
        serde_json::from_str(&line).unwrap()
    }
    pub fn sql(&mut self, sql: &str) -> Value {
        self.request(json!(sql))
    }
    pub fn close(&mut self) {
        self.input.take();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success());
                return;
            }
            assert!(Instant::now() < deadline, "native close deadline");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
impl Drop for Native {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
