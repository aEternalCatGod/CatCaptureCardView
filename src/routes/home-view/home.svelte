<script lang="ts">
    import "./style.css";

    let {
        onOpenDevice,
        onOpenSettings
    }: { onOpenDevice: () => void; onOpenSettings: () => void } = $props();
</script>

<section class="start">
    <h1>CatCaptureCardView</h1>
    <p>Show the picture from a capture card on this window.</p>

    <div class="start-actions">
        <button type="button" class="start-btn primary" onclick={onOpenDevice}>
            Open device
        </button>
        <button type="button" class="start-btn" onclick={onOpenSettings}>
            Settings
        </button>
    </div>

    <p class="start-hint">Press Escape to come back to this menu.</p>
</section>
