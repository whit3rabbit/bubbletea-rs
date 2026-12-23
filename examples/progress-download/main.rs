//! Progress Download Example
//!
//! Demonstrates:
//! - Real HTTP file downloads with animated progress bars
//! - Background download tasks with progress reporting
//! - Error handling during download process
//! - Real-time percentage display with smooth animations
//! - Window resize handling for progress bar sizing
//! - Completion detection with auto-quit after brief pause
//! - Command-line argument parsing for download URLs
//!
//! This example downloads actual files from HTTP URLs and displays
//! real-time progress with an animated progress bar. It demonstrates
//! how to integrate progress tracking with background async operations
//! in Bubble Tea applications.
//!
//! This is a faithful port of the Go Bubble Tea progress-download example
//! with identical behavior, UI, and command-line interface.
//!
//! Usage: cargo run -- --url https://example.com/file.zip

use bubbletea_rs::progress::bar;
use bubbletea_rs::{batch, quit, sequence, tick, Cmd, KeyMsg, Model, Msg, Program, WindowSizeMsg};
use clap::Parser;
use futures_util::StreamExt;
use lipgloss_extras::lipgloss::{Color, Style};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

/// Command line arguments
#[derive(Parser, Debug)]
#[command(name = "progress-download")]
#[command(about = "Download a file with an animated progress bar")]
struct Args {
    /// URL of the file to download
    #[arg(long)]
    url: String,
}

/// Message containing progress update (0.0 to 1.0)
#[derive(Debug, Clone)]
pub struct ProgressMsg(pub f64);

/// Message for progress bar animation frames
#[derive(Debug)]
pub struct ProgressFrameMsg;

/// Message indicating download error
#[derive(Debug)]
pub struct ProgressErrMsg {
    pub error: String,
}

/// Message for final pause before quit
#[derive(Debug)]
pub struct FinalPauseMsg;

/// Progress writer that handles the actual download and progress reporting
pub struct ProgressWriter {
    total: u64,
    downloaded: u64,
    file: File,
    progress_sender: mpsc::UnboundedSender<Msg>,
}

impl ProgressWriter {
    pub fn new(total: u64, file: File, progress_sender: mpsc::UnboundedSender<Msg>) -> Self {
        Self {
            total,
            downloaded: 0,
            file,
            progress_sender,
        }
    }

    /// Start the download process
    pub async fn start(
        &mut self,
        response: reqwest::Response,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut stream = response.bytes_stream();

        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    self.file.write_all(&chunk).await?;
                    self.downloaded += chunk.len() as u64;

                    if self.total > 0 {
                        let progress = self.downloaded as f64 / self.total as f64;
                        let _ = self
                            .progress_sender
                            .send(Box::new(ProgressMsg(progress)) as Msg);
                    }
                }
                Err(e) => return Err(Box::new(e)),
            }
        }

        Ok(())
    }
}

/// Animated progress bar with gradient (matching progress-animated example)
#[derive(Debug)]
pub struct AnimatedProgressBar {
    pub width: usize,
    pub current_percent: f64,
    pub target_percent: f64,
    pub animation_speed: f64,
    /// Whether a `ProgressFrameMsg` is already on its way
    pub animating: bool,
}

impl AnimatedProgressBar {
    pub fn new() -> Self {
        Self {
            width: 40,
            current_percent: 0.0,
            target_percent: 0.0,
            animation_speed: 0.15,
            animating: false,
        }
    }

    /// Set target percentage for animation
    pub fn set_percent(&mut self, percent: f64) -> Option<Cmd> {
        self.target_percent = percent.clamp(0.0, 1.0);

        // A running animation picks up the new target by itself. Starting a
        // second timer chain would make every later frame arrive twice.
        if self.animating {
            return None;
        }

        // If we need to animate, start frame messages
        self.animating = (self.current_percent - self.target_percent).abs() > 0.001;
        if self.animating {
            Some(tick(Duration::from_millis(16), |_| {
                Box::new(ProgressFrameMsg) as Msg
            })) // ~60fps
        } else {
            // Too close to see. Land exactly, so 100% is really reached.
            self.current_percent = self.target_percent;
            None
        }
    }

    /// Update animation frame
    pub fn update_animation(&mut self) -> Option<Cmd> {
        if (self.current_percent - self.target_percent).abs() > 0.001 {
            let diff = self.target_percent - self.current_percent;
            let step = diff * self.animation_speed;

            if step.abs() < 0.001 {
                self.current_percent = self.target_percent;
                self.animating = false;
                None // Animation complete
            } else {
                self.current_percent += step;
                // Continue animation
                Some(tick(Duration::from_millis(16), |_| {
                    Box::new(ProgressFrameMsg) as Msg
                }))
            }
        } else {
            self.current_percent = self.target_percent;
            self.animating = false;
            None // No animation needed
        }
    }

    /// Get current animated percentage
    pub fn percent(&self) -> f64 {
        self.current_percent
    }

    /// Render animated progress bar with gradient
    pub fn view(&self) -> String {
        let percent = self.current_percent.clamp(0.0, 1.0);
        format!("{} {:5.1}%", bar(self.width, percent), percent * 100.0)
    }
}

/// Receiving end of the download channel. `main` stores it here because
/// `Model::init` takes no arguments and only runs inside `Program::run`.
pub static PROGRESS_CHANNEL: Mutex<Option<mpsc::UnboundedReceiver<Msg>>> = Mutex::new(None);

/// Shared so the command that waits on it can outlive the borrow of the model
type ProgressReceiver = Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<Msg>>>;

/// Wrapper marking a message that came from the download task
#[derive(Debug)]
pub struct DownloadMsg(pub Msg);

/// Wait for news from the download, skipping to the newest message.
///
/// Chunks can arrive far faster than the screen refreshes. Showing each one
/// would leave the bar behind the real download.
pub fn wait_for_download(receiver: ProgressReceiver) -> Cmd {
    Box::pin(async move {
        let mut receiver = receiver.lock().await;
        let mut latest = receiver.recv().await?;
        while let Ok(newer) = receiver.try_recv() {
            latest = newer;
        }
        Some(Box::new(DownloadMsg(latest)) as Msg)
    })
}

/// The application state
#[derive(Debug)]
pub struct ProgressDownloadModel {
    pub progress: AnimatedProgressBar,
    pub error: Option<String>,
    pub progress_receiver: ProgressReceiver,
}

impl ProgressDownloadModel {
    pub fn new(receiver: mpsc::UnboundedReceiver<Msg>) -> Self {
        Self {
            progress: AnimatedProgressBar::new(),
            error: None,
            progress_receiver: Arc::new(tokio::sync::Mutex::new(receiver)),
        }
    }

    pub fn update_window_size(&mut self, width: u16, _height: u16) {
        // The bar shares its line with the padding and a label like " 100.0%"
        const PADDING: u16 = 2;
        const LABEL: u16 = 7;
        const MAX_WIDTH: usize = 80;

        let available_width = width.saturating_sub(PADDING + LABEL) as usize;
        self.progress.width = available_width.min(MAX_WIDTH);
    }

    /// Pass on the animation's next frame, or exit once the bar shows 100%.
    ///
    /// Waiting for the bar itself matters on a busy machine, where a pause
    /// started when the download ends can run out before the animation does.
    fn or_finish(&self, frame: Option<Cmd>) -> Option<Cmd> {
        if !self.progress.animating && self.progress.percent() >= 1.0 {
            // Use sequence to ensure final pause happens before quit (matching Go)
            return Some(sequence(vec![Self::final_pause(), quit()]));
        }
        frame
    }

    /// Create final pause command before quitting (matching Go's 750ms)
    fn final_pause() -> Cmd {
        tick(Duration::from_millis(750), |_| {
            Box::new(FinalPauseMsg) as Msg
        })
    }
}

impl Model for ProgressDownloadModel {
    fn init() -> (Self, Option<Cmd>) {
        let receiver = PROGRESS_CHANNEL
            .lock()
            .unwrap()
            .take()
            .expect("main stores the receiver before running the program");
        let model = Self::new(receiver);
        let cmd = wait_for_download(model.progress_receiver.clone());
        (model, Some(cmd))
    }

    fn update(&mut self, msg: Msg) -> Option<Cmd> {
        // Handle news from the download, then wait for more
        let msg = match msg.downcast::<DownloadMsg>() {
            Ok(news) => {
                let wait = wait_for_download(self.progress_receiver.clone());
                return Some(match self.update(news.0) {
                    Some(cmd) => batch(vec![cmd, wait]),
                    None => wait,
                });
            }
            Err(msg) => msg,
        };
        // Handle progress updates
        if let Some(progress_msg) = msg.downcast_ref::<ProgressMsg>() {
            let cmd = self.progress.set_percent(progress_msg.0);
            return self.or_finish(cmd);
        }

        // Handle animation frame messages
        if msg.downcast_ref::<ProgressFrameMsg>().is_some() {
            let cmd = self.progress.update_animation();
            return self.or_finish(cmd);
        }

        // Handle download errors
        if let Some(err_msg) = msg.downcast_ref::<ProgressErrMsg>() {
            self.error = Some(err_msg.error.clone());
            return Some(quit());
        }

        // Handle final pause before quit
        if msg.downcast_ref::<FinalPauseMsg>().is_some() {
            return None; // Just pause, quit will come from the sequence command
        }

        // Handle window size changes
        if let Some(size_msg) = msg.downcast_ref::<WindowSizeMsg>() {
            self.update_window_size(size_msg.width, size_msg.height);
            return None;
        }

        // Handle keyboard input - ANY key quits (matching Go behavior)
        if msg.downcast_ref::<KeyMsg>().is_some() {
            return Some(quit());
        }

        None
    }

    fn view(&self) -> String {
        const PADDING: &str = "  "; // 2 spaces padding (matching Go)

        // Show error if there was one (matching Go format)
        if let Some(error) = &self.error {
            return format!("Error downloading: {}\n", error);
        }

        // Style help text with gray color (matching Go's lipgloss style #626262)
        let help_style = Style::new().foreground(Color::from("#626262"));
        let help_text = help_style.render("Press any key to quit");

        // Match Go's view format exactly
        format!(
            "\n{}{}\n\n{}{}",
            PADDING,
            self.progress.view(),
            PADDING,
            help_text
        )
    }
}

async fn get_response(url: &str) -> Result<reqwest::Response, Box<dyn std::error::Error>> {
    let response = reqwest::get(url).await?;

    if !response.status().is_success() {
        return Err(format!("receiving status of {} for url: {}", response.status(), url).into());
    }

    Ok(response)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.url.is_empty() {
        eprintln!("URL is required");
        std::process::exit(1);
    }

    // Get the response to check content length
    let response = match get_response(&args.url).await {
        Ok(resp) => resp,
        Err(e) => {
            eprintln!("could not get response: {}", e);
            std::process::exit(1);
        }
    };

    // Don't add TUI if the header doesn't include content size
    // it's impossible to see progress without total (matching Go behavior)
    let content_length = match response.content_length() {
        Some(len) if len > 0 => len,
        _ => {
            eprintln!("can't parse content length, aborting download");
            std::process::exit(1);
        }
    };

    // Extract filename from URL
    let filename = Path::new(&args.url)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("downloaded_file");

    // Create the output file
    let file = match File::create(filename).await {
        Ok(f) => f,
        Err(e) => {
            eprintln!("could not create file: {}", e);
            std::process::exit(1);
        }
    };

    let program = Program::<ProgressDownloadModel>::builder().build()?;

    let (progress_sender, progress_receiver) = mpsc::unbounded_channel();
    *PROGRESS_CHANNEL.lock().unwrap() = Some(progress_receiver);

    // Create progress writer and start download in background
    let mut progress_writer = ProgressWriter::new(content_length, file, progress_sender.clone());

    // Spawn the download task
    tokio::spawn(async move {
        // Reported through the model: printing here would corrupt the screen,
        // and the program would wait forever for a download that has ended.
        if let Err(e) = progress_writer.start(response).await {
            let _ = progress_sender.send(Box::new(ProgressErrMsg {
                error: format!("Download error: {}", e),
            }) as Msg);
        }
    });

    // Run the program
    program.run().await?;

    Ok(())
}
