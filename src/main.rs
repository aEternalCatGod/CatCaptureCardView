mod signal;

use std::thread;
use std::time::Duration;
use crate::signal::signal_active_check;

fn main() {
    let device_path = "/dev/v4l/by-id/usb-Sonix_Technology_Co.__Ltd._Lenovo_FHD_Webcam_Audio_SN0001-video-index0";

    loop {
        if signal_active_check(device_path) {
            println!("Device is running");
        } else {
            println!("Device isn't running");
        }

        thread::sleep(Duration::from_secs(1));
    }
}
