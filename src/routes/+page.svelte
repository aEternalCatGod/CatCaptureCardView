<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import "./style.css";
    import HomeView from "./home-view/home.svelte";
    import DeviceView from "./device-view/device.svelte";
    import SettingsView from "./settings-view/settings.svelte";
    import { settingsManager as sm } from "./settings-view/settings-manager.svelte.js";

    /// The home screen is the menu. It is not a tab.
    type Screen = "home" | "device" | "settings";

    /// How often the app asks the backend if the card sends a picture.
    const SIGNAL_CHECK_MS = 5000;

    let screen = $state<Screen>("home");

    function showHome() {
        screen = "home";
    }

    /// Escape always goes back to the home menu.
    function handleKeydown(event: KeyboardEvent) {
        if (event.key === "Escape" && screen !== "home") showHome();
    }

    /// Asks the backend if the card sends a picture.
    async function isCardActive(): Promise<boolean> {
        try {
            return await invoke<boolean>("is_signal_active");
        } catch {
            /// The command is only there in the app window, not in the browser.
            return false;
        }
    }

    onMount(() => {
        sm.load();

        /// The setting picks the start screen once, before the user does anything.
        if (sm.startInDeviceView) {
            void isCardActive().then((active) => {
                if (active) screen = "device";
            });
        }
    });

    /// Keeps the check running in the background every 5 seconds while the app
    /// is open and the setting is on. It changes nothing on the screen. It
    /// pauses in the device view, because that view holds the card itself.
    $effect(() => {
        if (!sm.isLoaded || !sm.startInDeviceView) return;
        if (screen === "device") return;

        const timer = setInterval(() => void isCardActive(), SIGNAL_CHECK_MS);

        return () => clearInterval(timer);
    });
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="main-content">
    {#if screen === "home"}
        <HomeView
            onOpenDevice={() => (screen = "device")}
            onOpenSettings={() => (screen = "settings")}
        />
    {:else if screen === "device"}
        <DeviceView />
    {:else if screen === "settings"}
        <SettingsView onBack={showHome} />
    {/if}
</main>
