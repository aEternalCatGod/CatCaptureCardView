let isFullscreen = false;

/// Number of parts of the app that need the camera. The stream stays open
/// while at least one part holds it, and closes when the last one lets go.
let holders = 0;

/// The open stream, shared by the device view and the device search.
let stream: MediaStream | null = null;

/// Device id the open stream uses; `null` means the system default.
let streamDeviceId: string | null = null;

const videoConstraints: MediaTrackConstraints = {
    width: { ideal: 1920 },
    height: { ideal: 1080 },
    frameRate: { ideal: 60 }
};

function buildConstraints(deviceId: string | null): MediaTrackConstraints {
    return deviceId
        ? { ...videoConstraints, deviceId: { exact: deviceId } }
        : videoConstraints;
}

/// Opens the stream, or returns the open one when it already fits.
async function getStream(deviceId: string | null): Promise<MediaStream> {
    if (stream && streamDeviceId === deviceId) return stream;

    stopStream();

    stream = await navigator.mediaDevices.getUserMedia({
        video: buildConstraints(deviceId),
        /// The preview has no sound, and some capture cards have no audio
        /// input, so asking for audio makes the whole request fail.
        audio: false
    });
    streamDeviceId = deviceId;

    return stream;
}

/// Stops the open stream, if any. Does not change the holder count.
export function stopStream(): void {
    stream?.getTracks().forEach((track) => track.stop());
    stream = null;
    streamDeviceId = null;
}

function holdStream(): void {
    holders += 1;
}

/// Drops one holder; closes the stream when nobody is left.
function releaseStream(): void {
    holders = Math.max(0, holders - 1);

    if (holders === 0) stopStream();
}

/// Opens the capture device and shows it in the video element.
/// The caller must call `stopCapture` when the element is done with it.
export async function startCapture(
    videoEl: HTMLVideoElement,
    deviceId: string | null
): Promise<MediaStream> {
    holdStream();

    try {
        const activeStream = await getStream(deviceId);

        videoEl.srcObject = activeStream;

        /// Autoplay can still be blocked in the webview. Start playback
        /// explicitly so the first frame is shown.
        try {
            await videoEl.play();
        } catch {
            /// Autoplay can stay blocked; the view reports it on its own.
        }

        return activeStream;
    } catch (error) {
        releaseStream();
        throw error;
    }
}

/// Detaches the stream from the element and drops its holder.
export function stopCapture(videoEl: HTMLVideoElement | null): void {
    if (videoEl) videoEl.srcObject = null;

    releaseStream();
}

/// Lists the video inputs. Device names are only given out after the app has
/// permission, so the stream is opened briefly when nothing else uses it.
export async function listVideoInputs(): Promise<MediaDeviceInfo[]> {
    if (!stream) {
        try {
            await getStream(null);
        } catch {
            /// Without permission the names stay empty; the list still works.
        }

        if (holders === 0) stopStream();
    }

    const devices = await navigator.mediaDevices.enumerateDevices();

    return devices.filter((device) => device.kind === "videoinput");
}

export async function toggleFullscreen(): Promise<void> {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    isFullscreen = !isFullscreen;
    await getCurrentWindow().setFullscreen(isFullscreen);
}

export async function setFullscreen(fullscreen: boolean): Promise<void> {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    isFullscreen = fullscreen;
    await getCurrentWindow().setFullscreen(isFullscreen);
}
