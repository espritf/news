use crate::transformer::{self, Stage};
use anyhow::{bail, Result};
use chrono::{Local, NaiveDate};
use diesel::SqliteConnection;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

// silence after each spoken part, in seconds
const PAUSE: u32 = 2;

// speak today's published news and upload the audio to NEWS_AUDIO_ENDPOINT
pub fn narrate(conn: &mut SqliteConnection) -> Result<()> {
    let date = Local::now().date_naive();
    let news = transformer::restore(conn, Stage::Published(date))?;

    if news.is_empty() {
        tracing::info!("No published news for {}", date);
        return Ok(());
    }

    let dir = PathBuf::from(format!("var/audio/{date}"));
    fs::create_dir_all(&dir)?;

    // koko skips empty lines, so each part is spoken separately and the pauses are added on join
    let mut texts = vec![format!("News for {}.", date.format("%A, %B %-d"))];
    texts.extend(news.iter().map(|n| format!("{}\n{}\n", n.title, n.content)));

    let mut parts = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let transcript = dir.join(format!("{i:02}.md"));
        let audio = transcript.with_extension("mp3");
        fs::write(&transcript, text)?;
        run(Command::new("read-md").arg(&transcript).arg(&audio))?;
        parts.push(audio);
    }

    let output = dir.with_extension("mp3");
    join(&parts, &output)?;
    tracing::info!("Narrated {} news to {}", news.len(), output.display());

    upload(date, &output)
}

// concatenate the parts into one MP3 with a pause after each part
fn join(parts: &[PathBuf], output: &Path) -> Result<()> {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-loglevel", "error"]);
    let mut filter = String::new();
    for (i, part) in parts.iter().enumerate() {
        cmd.arg("-i").arg(part);
        filter.push_str(&format!("[{i}]apad=pad_dur={PAUSE}[a{i}];"));
    }
    for i in 0..parts.len() {
        filter.push_str(&format!("[a{i}]"));
    }
    filter.push_str(&format!("concat=n={}:v=0:a=1", parts.len()));
    cmd.args(["-filter_complex", &filter, "-codec:a", "libmp3lame", "-qscale:a", "2"]);
    run(cmd.arg(output))
}

fn upload(date: NaiveDate, file: &Path) -> Result<()> {
    let endpoint = std::env::var("NEWS_AUDIO_ENDPOINT")?;
    let token = std::env::var("NEWS_API_TOKEN")?;

    let response = reqwest::blocking::Client::new()
        .put(format!("{endpoint}/{date}"))
        .header("auth", token)
        .timeout(Duration::from_secs(300))
        .body(fs::read(file)?)
        .send()?;

    if !response.status().is_success() {
        bail!("Failed to upload audio. Response with status {}", response.status());
    }

    tracing::info!("Audio for {} uploaded", date);
    Ok(())
}

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        bail!("{:?} failed with {}", cmd.get_program(), status);
    }
    Ok(())
}
