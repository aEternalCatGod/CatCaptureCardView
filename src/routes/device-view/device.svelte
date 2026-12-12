<script lang="ts">
    import { onDestroy, onMount } from "svelte";
    import {
        setFullscreen,
        startCapture,
        stopCapture,
        toggleFullscreen
    } from "./device-manager.ts";
    import { settingsManager as sm } from "../settings-view/settings-manager.svelte.js";
    import "./style.css";

    let videoEl: HTMLVideoElement;
    let captureError = $state<string | null>(null);

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === "F11") {
            event.preventDefault();
            void toggleFullscreen();
        } else if (event.key === "Escape") {
            void setFullscreen(false);
        }
    }

    onMount(async () => {
        try {
            await startCapture(videoEl, sm.deviceId);
        } catch (error) {
            captureError = error instanceof Error ? error.message : String(error);
        }
    });

    onDestroy(() => {
        stopCapture(videoEl);
    });
</script>

<svelte:window onkeydown={handleKeydown} />

<main
        class="video-container"
        role="presentation"
        ondblclick={() => void toggleFullscreen()}
>
    <!-- svelte-ignore a11y_media_has_caption -->
    <video bind:this={videoEl} autoplay muted playsinline></video>

    {#if captureError}
        <p class="capture-error">
            Could not open the video input: {captureError}
        </p>
    {/if}
</main>
