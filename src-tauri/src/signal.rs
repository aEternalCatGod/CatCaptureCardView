use v4l::buffer::Type;
use v4l::io::mmap::Stream;
use v4l::io::traits::CaptureStream;
use v4l::Device;

/// Capture card used to look for a picture.
pub const DEVICE_PATH: &str =
    "/dev/v4l/by-id/usb-Sonix_Technology_Co.__Ltd._Lenovo_FHD_Webcam_Audio_SN0001-video-index0";

pub fn is_active(path: &str) -> bool {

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
