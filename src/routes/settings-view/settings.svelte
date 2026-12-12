<script lang="ts">
    import { settingsManager as sm } from "./settings-manager.svelte.js";
    import { listVideoInputs } from "../device-view/device-manager.ts";
    import "./style.css";

    let { onBack }: { onBack: () => void } = $props();

    let devices = $state<MediaDeviceInfo[]>([]);
    let scanning = $state(false);
    let scanError = $state<string | null>(null);
    let hasSearched = $state(false);

    function setStartInDeviceView(event: Event) {
        sm.startInDeviceView = (event.currentTarget as HTMLInputElement).checked;
        sm.save();
    }

    async function searchDevices() {
        scanning = true;
        scanError = null;

        try {
            devices = await listVideoInputs();
            hasSearched = true;
        } catch (error) {
            scanError = error instanceof Error ? error.message : String(error);
        } finally {
            scanning = false;
        }
    }

    function useDevice(deviceId: string) {
        sm.deviceId = deviceId;
        sm.save();
    }

    function useDefaultDevice() {
        sm.deviceId = null;
        sm.save();
    }
</script>

<section class="view">
    <div class="view-head">
        <h1>Settings</h1>
        <button type="button" class="view-btn" onclick={onBack}>Back to menu</button>
    </div>

    <div class="setting-row">
        <label class="setting-label" for="start-in-device">
            Start in the device view when the card sends a picture
        </label>
        <input
            id="start-in-device"
            type="checkbox"
            checked={sm.startInDeviceView}
            onchange={setStartInDeviceView}
        />
    </div>
    <p class="setting-hint">
        On: at start the app asks if the card has a picture, and opens the device
        view when it has one. Off: the app always starts on the home menu. The app
        keeps checking in the background every 5 seconds, but it does not change
        the screen by itself.
    </p>

    <div class="setting-row">
        <span class="setting-label">Video input</span>
        <button type="button" class="view-btn" disabled={scanning} onclick={searchDevices}>
            {scanning ? "Searching…" : "Search for devices"}
        </button>
    </div>
    <p class="setting-hint">
        The search asks the system for the video inputs. The camera may open for a
        moment to read the names.
    </p>

    {#if scanError}
        <p class="setting-error">Search failed: {scanError}</p>
    {/if}

    {#if hasSearched}
        {#if devices.length === 0}
            <p class="setting-hint">No video input was found. Plug one in and search again.</p>
        {:else}
            <ul class="device-list">
                <li class="device-item">
                    <span class="device-name">System default</span>
                    {#if sm.deviceId === null}
                        <span class="device-tag">In use</span>
                    {:else}
                        <button type="button" class="view-btn" onclick={useDefaultDevice}>
                            Use
                        </button>
                    {/if}
                </li>

                {#each devices as device, index (device.deviceId)}
                    <li class="device-item">
                        <span class="device-name">
                            {device.label || `Video input ${index + 1}`}
                        </span>
                        {#if sm.deviceId === device.deviceId}
                            <span class="device-tag">In use</span>
                        {:else}
                            <button
                                type="button"
                                class="view-btn"
                                onclick={() => useDevice(device.deviceId)}
                            >
                                Use
                            </button>
                        {/if}
                    </li>
                {/each}
            </ul>
        {/if}
    {/if}
</section>
