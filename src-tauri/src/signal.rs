use std::path::{Path, PathBuf};
use v4l::buffer::Type;
use v4l::io::mmap::Stream;
use v4l::io::traits::CaptureStream;
use v4l::Device;

/// Folder with one stable name per video device (camera or capture card).
const BY_ID_DIR: &str = "/dev/v4l/by-id";

/// Returns the picture node of every video device on the system.
/// The names in `by-id` stay the same after a restart, so the app finds a
/// device again even when its `/dev/videoN` number changes.
pub fn video_device_paths() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(BY_ID_DIR) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();

            // Some devices add a second node that only moves metadata, not
            // pictures. Only the `index0` node can send frames.
            if name.ends_with("-video-index0") {
                paths.push(entry.path());
            }
        }
    }

    // Systems without `by-id` links still have plain nodes.
    if paths.is_empty() {
        for index in 0..32 {
            let path = PathBuf::from(format!("/dev/video{index}"));

            if path.exists() {
                paths.push(path);
            }
        }
    }

    paths.sort();

    paths
}

/// True when any camera or capture card sends a picture.
pub fn is_any_active() -> bool {
    video_device_paths().iter().any(|path| is_active(path))
}

pub fn is_active(path: &Path) -> bool {

    //Is dev(Device) plugged in
    let Ok(dev) = Device::with_path(path)
    else {
        return false
    };

    //Check if dev is ready
    let Ok(mut stream) = Stream::with_buffers(&dev, Type::VideoCapture, 2)
    else {
        return false
    };


    let mut pollfd = libc::pollfd {
        fd: dev.handle().fd(),
        events: libc::POLLIN,
        revents: 0,
    };


    let data_ready = unsafe { libc::poll(&mut pollfd, 1, 300) };

    if data_ready <= 0 {
        return false // Timeout -> No Data from dev
    }

    //Check brightness
    let _ = stream.next(); // Skip first frame

    if let Ok((frame_data, _)) = stream.next() {

        // Sample every 100th byte and check if brighter than 25
        let bright_pixels = frame_data
            .iter()
            .step_by(100)
            .filter(|&&val| val > 25)
            .count();
        let sampled_pixels = frame_data.len() / 100;

        // If more than 2% of sampled pixels are bright -> signal is ON
        return bright_pixels > (sampled_pixels / 50);
    }

    false
}
