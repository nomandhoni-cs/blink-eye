//! Plays the end-of-break chime (`done.mp3`) off the UI thread.

use std::{fs::File, io::BufReader, path::PathBuf, sync::Mutex, thread::JoinHandle};

static PLAYING: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

pub fn play(path: PathBuf) {
    let handle = std::thread::spawn(move || {
        if let Err(error) = play_blocking(path) {
            eprintln!("could not play sound: {error}");
        }
    });
    if let Ok(mut playing) = PLAYING.lock() {
        *playing = Some(handle);
    }
}

/// Blocks until the current chime ends.
pub fn wait() {
    let handle = PLAYING.lock().ok().and_then(|mut playing| playing.take());
    if let Some(handle) = handle {
        let _ = handle.join();
    }
}

fn play_blocking(path: PathBuf) -> anyhow::Result<()> {
    let (_stream, output) = rodio::OutputStream::try_default()?;
    let sink = rodio::Sink::try_new(&output)?;
    sink.append(rodio::Decoder::new(BufReader::new(File::open(path)?))?);
    sink.sleep_until_end();
    Ok(())
}
