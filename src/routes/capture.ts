let isFullscreen = false;

export async function startCapture(videoEl: HTMLVideoElement): Promise<MediaStream | null> {
    try {
        const stream = await navigator.mediaDevices.getUserMedia({
            video: {
                width: { ideal: 1920 },
                height: { ideal: 1080 },
                frameRate: { ideal: 60 }
            },
            audio: true
        });

        videoEl.srcObject = stream;
        return stream;
    } catch (error) {
        console.error("Failed to open capture device:", error);
        return null;
    }
}

export function stopCapture(stream: MediaStream | null): void {
    stream?.getTracks().forEach((track) => track.stop());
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
