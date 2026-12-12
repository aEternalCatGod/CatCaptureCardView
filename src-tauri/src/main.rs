// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod signal;

use std::thread;
use std::time::Duration;

const DEVICE_PATH: &str =
    "/dev/v4l/by-id/usb-Sonix_Technology_Co.__Ltd._Lenovo_FHD_Webcam_Audio_SN0001-video-index0";

fn main() {
    thread::spawn(|| loop {
        if signal::is_active(DEVICE_PATH) {
            println!("Device is running");
        } else {
            println!("Device isn't running");
        }

        thread::sleep(Duration::from_secs(1));
    });

    catcapturecardview_lib::run();
}
