<script lang="ts">
    import { onMount, onDestroy } from "svelte";
    import { startCapture, stopCapture, toggleFullscreen, setFullscreen } from "./capture";
    import "./style.css";

    let videoEl: HTMLVideoElement;
    let activeStream: MediaStream | null = null;

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === "F11") {
            event.preventDefault();
            toggleFullscreen();
        } else if (event.key === "Escape") {
            setFullscreen(false);
        }
    }

    onMount(async () => {
        activeStream = await startCapture(videoEl);
        await setFullscreen(true);
    });

    onDestroy(() => {
        stopCapture(activeStream);
    });
</script>

<svelte:window on:keydown={handleKeydown} />

<main class="video-container" on:dblclick={toggleFullscreen}>
    <!-- svelte-ignore a11y-media-has-caption -->
    <video bind:this={videoEl} autoplay playsinline></video>
</main>
