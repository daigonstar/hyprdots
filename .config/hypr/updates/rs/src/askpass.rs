//! sudo's password, asked for in the window instead of the terminal. While an update runs, a `sudo` of ours is first on
//! its PATH and runs the real one with -A, so every sudo (pacman's, paru's and makepkg's) asks SUDO_ASKPASS: this
//! binary, which hands the prompt to the window over a private socket and prints the answer for sudo. The password goes
//! from the window to sudo through that socket and stdout only: never a command line, a file or the terminal.
//! The same pattern as the installer's install/askpass.

use std::fs::{self, DirBuilder};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

/// Set for the update only: the socket the window listens on. With it, this binary is the askpass helper.
pub const ENV: &str = "HYPRDOTS_UPDATES_ASKPASS";
const MAX_PROMPT: u64 = 1024;

/// The helper's side, run by sudo with the prompt as its argument: ask the window, print what it answers. No answer
/// (Cancel, or the window gone) is exit 1, and sudo gives up.
pub fn client(socket: &str, prompt: &str) -> ExitCode {
    let ask = || -> io::Result<Vec<u8>> {
        let mut link = UnixStream::connect(socket)?;
        link.write_all(prompt.replace('\n', " ").as_bytes())?;
        link.write_all(b"\n")?;
        link.shutdown(std::net::Shutdown::Write)?;
        let mut answer = Vec::new();
        link.read_to_end(&mut answer)?;
        Ok(answer)
    };
    match ask() {
        Ok(answer) if !answer.is_empty() => {
            let mut out = io::stdout().lock();
            let ok = out.write_all(&answer).and_then(|_| out.write_all(b"\n")).and_then(|_| out.flush()).is_ok();
            if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        _ => ExitCode::FAILURE,
    }
}

/// The window's side: a private folder with the socket and the sudo wrapper, removed when the update ends.
pub struct Server {
    dir: PathBuf,
    pub listener: UnixListener,
}

impl Server {
    pub fn new(runtime_dir: &Path) -> io::Result<Server> {
        clear_stale(runtime_dir);
        let dir = runtime_dir.join(format!("hyprdots-updates-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        DirBuilder::new().mode(0o700).create(&dir)?;
        let bin = dir.join("bin");
        DirBuilder::new().mode(0o700).create(&bin)?;
        let wrapper = bin.join("sudo");
        fs::write(
            &wrapper,
            "#!/bin/sh\n# Made by the Updates window: sudo asks the window for the password\nexec \"${HYPRDOTS_REAL_SUDO:-/usr/bin/sudo}\" -A \"$@\"\n",
        )?;
        fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700))?;
        let listener = UnixListener::bind(dir.join("askpass.sock"))?;
        listener.set_nonblocking(true)?;
        Ok(Server { dir, listener })
    }

    /// Goes first on the update's PATH
    pub fn bin_dir(&self) -> PathBuf {
        self.dir.join("bin")
    }

    pub fn socket(&self) -> PathBuf {
        self.dir.join("askpass.sock")
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Folders left by an Updates window that was killed (its own clean-up never ran): its process is gone
fn clear_stale(runtime_dir: &Path) {
    let Ok(entries) = fs::read_dir(runtime_dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let pid = name.to_str().and_then(|n| n.strip_prefix("hyprdots-updates-")).and_then(|p| p.parse::<u32>().ok());
        if let Some(pid) = pid
            && pid != std::process::id()
            && !Path::new(&format!("/proc/{pid}")).exists()
        {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// The prompt a helper sent: one line, which it writes straight after connecting
pub fn read_prompt(stream: &UnixStream) -> String {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut line = String::new();
    let _ = BufReader::new(stream.take(MAX_PROMPT)).read_line(&mut line);
    line.trim().to_string()
}

/// The answer, and the end of that helper's question
pub fn answer(mut stream: UnixStream, password: &str) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.write_all(password.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_and_its_answer() {
        let runtime = std::env::temp_dir().join(format!("askpass-test-{}", std::process::id()));
        fs::create_dir_all(&runtime).unwrap();
        // a folder from a window that is gone goes; one from a running process stays
        let stale = runtime.join("hyprdots-updates-4000000");
        let alive = runtime.join("hyprdots-updates-1");
        fs::create_dir_all(&stale).unwrap();
        fs::create_dir_all(&alive).unwrap();
        let server = Server::new(&runtime).unwrap();
        assert!(!stale.exists() && alive.exists());
        assert_eq!(fs::metadata(&server.dir).unwrap().permissions().mode() & 0o777, 0o700);
        let wrapper = fs::read_to_string(server.bin_dir().join("sudo")).unwrap();
        assert!(wrapper.contains("exec \"${HYPRDOTS_REAL_SUDO:-/usr/bin/sudo}\" -A \"$@\""));

        let socket = server.socket().to_string_lossy().into_owned();
        let helper = std::thread::spawn(move || {
            let mut link = UnixStream::connect(&socket).unwrap();
            link.write_all(b"[sudo] password for robb: \n").unwrap();
            link.shutdown(std::net::Shutdown::Write).unwrap();
            let mut answer = String::new();
            link.read_to_string(&mut answer).unwrap();
            answer
        });
        let stream = loop {
            match server.listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(10)),
                Err(e) => panic!("{e}"),
            }
        };
        assert_eq!(read_prompt(&stream), "[sudo] password for robb:");
        answer(stream, "hunter2");
        assert_eq!(helper.join().unwrap(), "hunter2");

        // Cancel: the helper hears nothing and fails, so sudo gives up
        let dir = server.dir.clone();
        let sock = server.socket().to_string_lossy().into_owned();
        let helper = std::thread::spawn(move || client(&sock, "Password:"));
        let stream = loop {
            if let Ok((s, _)) = server.listener.accept() {
                break s;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        drop(stream);
        assert_eq!(helper.join().unwrap(), ExitCode::FAILURE);
        drop(server);
        assert!(!dir.exists(), "the folder goes with the update");
        let _ = fs::remove_dir_all(runtime);
    }
}
