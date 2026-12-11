#[cfg(target_os = "macos")]
mod macos {
    use brahm_reminders::{SpeechService, SpeechStatus, Utterance, Voice};
    use std::{
        io::{self, Write},
        process::{Child, Command, Stdio},
    };

    #[derive(Default)]
    pub(super) struct Say(Option<Child>);

    impl Say {
        pub(super) fn finished(&mut self) -> io::Result<Option<bool>> {
            let Some(child) = &mut self.0 else {
                return Ok(None);
            };
            if let Some(status) = child.try_wait()? {
                self.0 = None;
                return Ok(Some(status.success()));
            }
            Ok(None)
        }
    }

    impl SpeechService for Say {
        type Error = io::Error;

        fn voices(&self) -> io::Result<Vec<Voice>> {
            let output = Command::new("/usr/bin/say").args(["-v", "?"]).output()?;
            if !output.status.success() {
                return Err(io::Error::other("Voice enumeration failed"));
            }
            Ok(String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter_map(|line| {
                    let (voice_and_language, _) = line.split_once('#')?;
                    let (voice, language) = voice_and_language.trim_end().rsplit_once(' ')?;
                    Some(Voice {
                        id: voice.trim_end().into(),
                        language: language.into(),
                    })
                })
                .collect())
        }

        fn speak(&mut self, utterance: Utterance<'_>) -> io::Result<()> {
            self.cancel()?;
            // The default output level follows the OS. The probe uses volume 1 only.
            if utterance.volume != 1.0 || !utterance.rate.is_finite() || utterance.rate <= 0.0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Unsupported speech settings",
                ));
            }
            let mut command = Command::new("/usr/bin/say");
            if let Some(voice) = utterance.voice {
                command.args(["-v", voice]);
            }
            if utterance.rate != 1.0 {
                command.args([
                    "-r",
                    &((175.0 * utterance.rate).clamp(1.0, 500.0) as u32).to_string(),
                ]);
            }
            let mut child = command
                .args(["-f", "-"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            let write = child
                .stdin
                .take()
                .expect("piped speech input")
                .write_all(utterance.text.as_bytes());
            self.0 = Some(child);
            if let Err(error) = write {
                let _ = self.cancel();
                return Err(error);
            }
            Ok(())
        }

        fn cancel(&mut self) -> io::Result<()> {
            if let Some(child) = &mut self.0 {
                if child.try_wait()?.is_none() {
                    if let Err(error) = child.kill() {
                        if child.try_wait()?.is_none() {
                            return Err(error);
                        }
                    }
                    child.wait()?;
                }
                self.0 = None;
            }
            Ok(())
        }

        fn status(&self) -> SpeechStatus {
            if self.0.is_some() {
                SpeechStatus::Speaking
            } else {
                SpeechStatus::Idle
            }
        }
    }

    impl Drop for Say {
        fn drop(&mut self) {
            let _ = self.cancel();
        }
    }
}

#[derive(Default)]
pub(crate) struct Playback {
    #[cfg(target_os = "macos")]
    native: macos::Say,
    owner: Option<(i64, i64)>,
    feedback: Option<&'static str>,
    generation: u64,
}

impl Playback {
    pub(crate) fn voices(&self) -> Vec<brahm_reminders::Voice> {
        #[cfg(target_os = "macos")]
        {
            use brahm_reminders::SpeechService;
            self.native.voices().unwrap_or_default()
        }
        #[cfg(not(target_os = "macos"))]
        Vec::new()
    }

    pub(crate) fn status(&self) -> &'static str {
        self.feedback.unwrap_or(if cfg!(target_os = "macos") {
            "Ready for system speech"
        } else {
            "Unavailable on this platform; visual delivery only"
        })
    }

    pub(crate) fn play(
        &mut self,
        text: &str,
        owner: Option<(i64, i64)>,
        voice: Option<&str>,
        rate: u16,
    ) -> bool {
        #[cfg(target_os = "macos")]
        {
            use brahm_reminders::{SpeechService, Utterance};
            self.stop();
            let result = self.native.speak(Utterance {
                text,
                voice,
                rate: f32::from(rate) / 100.0,
                volume: 1.0,
            });
            if result.is_ok() {
                self.owner = owner;
                self.feedback = Some("System speech in progress");
                return true;
            }
            self.feedback = Some("System speech could not start; use the visual reminder");
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (text, owner, voice, rate);
        false
    }

    pub(crate) fn stop_owner(&mut self, owner: (i64, i64)) {
        if self.owner == Some(owner) {
            self.stop();
        }
    }

    pub(crate) fn is_active(&self) -> bool {
        #[cfg(target_os = "macos")]
        {
            use brahm_reminders::{SpeechService, SpeechStatus};
            self.native.status() == SpeechStatus::Speaking
        }
        #[cfg(not(target_os = "macos"))]
        false
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn stop(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        #[cfg(target_os = "macos")]
        {
            use brahm_reminders::{SpeechService, SpeechStatus};
            if self.native.status() == SpeechStatus::Speaking {
                if self.native.cancel().is_err() {
                    self.feedback = Some("System speech could not be stopped");
                    return;
                }
                self.feedback = Some("System speech stopped");
            }
        }
        self.owner = None;
    }

    // Return whether to check again and whether the UI needs a refresh.
    pub(crate) fn poll(&mut self) -> (bool, bool, Option<(i64, i64)>) {
        #[cfg(target_os = "macos")]
        {
            use brahm_reminders::{SpeechService, SpeechStatus};
            if self.native.status() != SpeechStatus::Speaking {
                return (false, false, None);
            }
            let (status, finished) = match self.native.finished() {
                Ok(None) => return (true, false, None),
                Ok(Some(true)) => ("System speech process finished", self.owner.take()),
                Ok(Some(false)) => ("System speech failed; use the visual reminder", None),
                Err(_) => {
                    self.feedback = Some("Could not check system speech status");
                    return (false, true, None);
                }
            };
            self.feedback = Some(status);
            self.owner = None;
            (false, true, finished)
        }
        #[cfg(not(target_os = "macos"))]
        (false, false, None)
    }
}
