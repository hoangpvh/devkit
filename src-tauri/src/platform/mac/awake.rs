use std::process::{Child, Command, Stdio};

const CAFFEINATE: &str = "/usr/bin/caffeinate";

fn caffeinate_args(minutes: Option<u64>, keep_display_on: bool) -> Vec<String> {
    let mut args = vec!["-i".to_owned()];
    if keep_display_on {
        args.push("-d".into());
    }
    if let Some(minutes) = minutes {
        args.extend(["-t".into(), (minutes * 60).to_string()]);
    }
    // Ties caffeinate to DevKit so a quit or crash never leaves the Mac awake.
    args.extend(["-w".into(), std::process::id().to_string()]);
    args
}

pub struct Assertion(Child);

impl Assertion {
    pub fn start(minutes: Option<u64>, keep_display_on: bool) -> Result<Self, String> {
        Command::new(CAFFEINATE)
            .args(caffeinate_args(minutes, keep_display_on))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(Self)
            .map_err(|error| error.to_string())
    }

    pub fn is_over(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(Some(_)) | Err(_))
    }

    pub fn end(mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_caffeinate_arguments() {
        let pid = std::process::id().to_string();
        assert_eq!(caffeinate_args(None, false), vec!["-i", "-w", &pid]);
        assert_eq!(caffeinate_args(Some(30), true), vec!["-i", "-d", "-t", "1800", "-w", &pid]);
    }
}
