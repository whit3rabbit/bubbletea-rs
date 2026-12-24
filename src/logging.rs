//! Logging utilities for bubbletea-rs applications.
//!
//! This module provides file-based logging functionality for Bubble Tea applications.
//! Logging is controlled by the `logging` feature flag and requires the `log` crate
//! for actual log output.
//!
//! # Features
//!
//! - File-based logging with automatic file creation
//! - Append-only logging to preserve existing log data
//! - Graceful degradation when logging feature is disabled
//!
//! # Usage
//!
//! ```rust,no_run
//! use bubbletea_rs::logging::log_to_file;
//!
//! // Set up logging to a file
//! if let Err(e) = log_to_file("app.log", "MyApp") {
//!     eprintln!("Failed to initialize logging: {}", e);
//! }
//!
//! // Now you can use standard log macros (when the `logging` feature is enabled)
//! #[cfg(feature = "logging")]
//! log::info!("Application started");
//! #[cfg(feature = "logging")]
//! log::error!("Something went wrong");
//! ```

use crate::Error;
use std::path::Path;

/// Set up file logging for the application.
///
/// This function initializes file-based logging by creating or opening the specified
/// log file in append mode. The file will be created if it doesn't exist, and new
/// log entries will be appended to preserve existing log data.
///
/// # Arguments
///
/// * `path` - The file path where logs should be written. Can be any type that
///   implements `AsRef<Path>`, such as `&str`, `String`, or `PathBuf`.
/// * `prefix` - A prefix string used for identifying log entries from this application.
///   This is logged as an info message when logging is initialized.
///
/// # Returns
///
/// Returns `Ok(())` if logging was successfully initialized, or an `Error` if:
/// - The log file cannot be created or opened
/// - File permissions prevent writing to the specified path
/// - The logging feature is not enabled (when compiled without the `logging` feature)
///
/// # Examples
///
/// ```rust,no_run
/// use bubbletea_rs::logging::log_to_file;
/// use std::path::PathBuf;
///
/// // Using a string path
/// log_to_file("application.log", "MyApp")?;
///
/// // Using a PathBuf
/// let log_path = PathBuf::from("logs").join("app.log");
/// log_to_file(log_path, "MyApp")?;
///
/// // Using a relative path
/// log_to_file("./logs/debug.log", "Debug")?;
/// # Ok::<(), bubbletea_rs::Error>(())
/// ```
///
/// # Errors
///
/// This function will return an error if:
/// - The file cannot be created due to permission issues
/// - The parent directory doesn't exist and cannot be created
/// - The logging feature is not enabled at compile time
///
/// # Feature Requirements
///
/// This function requires the `logging` feature to be enabled. When compiled
/// without this feature, it will always return an error indicating that
/// logging is not available.
#[cfg(feature = "logging")]
pub fn log_to_file(path: impl AsRef<Path>, prefix: &str) -> Result<(), Error> {
    use std::fs::OpenOptions;

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path.as_ref())?;

    let logger = FILE_LOGGER.get_or_init(|| FileLogger {
        inner: std::sync::Mutex::new(None),
    });
    *logger.inner.lock().unwrap_or_else(|e| e.into_inner()) = Some((file, prefix.to_string()));
    let _ = log::set_logger(logger);
    log::set_max_level(log::LevelFilter::Info);

    log::info!("Logging initialized with prefix: {prefix}");

    Ok(())
}

#[cfg(feature = "logging")]
struct FileLogger {
    inner: std::sync::Mutex<Option<(std::fs::File, String)>>,
}

#[cfg(feature = "logging")]
impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record<'_>) {
        use std::io::Write;

        if !self.enabled(record.metadata()) {
            return;
        }
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((ref mut file, ref prefix)) = *guard {
            let line = if prefix.is_empty() {
                format!("[{}] {}\n", record.level(), record.args())
            } else {
                format!("[{}] {}: {}\n", record.level(), prefix, record.args())
            };
            let _ = file.write_all(line.as_bytes());
            let _ = file.flush();
        }
    }

    fn flush(&self) {
        use std::io::Write;

        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((ref mut file, _)) = *guard {
            let _ = file.flush();
        }
    }
}

#[cfg(feature = "logging")]
static FILE_LOGGER: std::sync::OnceLock<FileLogger> = std::sync::OnceLock::new();

/// Set up file logging for the application (feature-disabled version).
///
/// This is a stub implementation that always returns an error when the `logging`
/// feature is not enabled. It provides a graceful way to handle logging calls
/// in code that may or may not have logging support enabled.
///
/// # Arguments
///
/// * `_path` - The file path (ignored when logging is disabled)
/// * `_prefix` - The prefix string (ignored when logging is disabled)
///
/// # Returns
///
/// Always returns an `Error::Configuration` indicating that the logging feature
/// is not enabled.
///
/// # Examples
///
/// ```rust,ignore
/// // This will always fail when logging feature is disabled
/// match log_to_file("app.log", "MyApp") {
///     Ok(()) => println!("Logging enabled"),
///     Err(e) => eprintln!("Logging not available: {}", e),
/// }
/// ```
///
/// # Errors
///
/// Always returns `Error::Configuration` with a message explaining that the
/// logging feature must be enabled to use this function.
#[cfg(not(feature = "logging"))]
pub fn log_to_file(_path: impl AsRef<Path>, _prefix: &str) -> Result<(), Error> {
    Err(Error::Configuration(
        "Logging feature is not enabled. Enable the 'logging' feature to use log_to_file."
            .to_string(),
    ))
}

#[cfg(all(test, feature = "logging"))]
mod tests {
    use super::*;

    #[test]
    fn log_to_file_writes_records_to_disk() {
        let path = std::env::temp_dir().join(format!(
            "bubbletea_rs_log_test_{}_{}.log",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        log_to_file(&path, "TestApp").expect("log_to_file failed");
        log::info!("hello from test");

        let contents = std::fs::read_to_string(&path).expect("read log file");
        let _ = std::fs::remove_file(&path);

        assert!(
            contents.contains("[INFO] TestApp: Logging initialized with prefix: TestApp"),
            "unexpected log contents: {contents:?}"
        );
        assert!(
            contents.contains("[INFO] TestApp: hello from test"),
            "unexpected log contents: {contents:?}"
        );
    }
}
