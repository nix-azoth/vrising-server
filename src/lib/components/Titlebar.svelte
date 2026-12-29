<script lang="ts">
    import { onMount } from "svelte";
    import { getCurrentWindow } from "@tauri-apps/api/window";

    const window = getCurrentWindow();
    let maximized = $state(false);

    onMount(() => {
        const update = async () => (maximized = await window.isMaximized());
        update();
        const stop = window.onResized(update);
        return () => stop.then((f) => f());
    });
</script>

<header class="titlebar">
    <div class="drag" data-tauri-drag-region></div>

    <button aria-label="Minimizar" onclick={() => window.minimize()}>
        <svg viewBox="0 0 10 10"><path d="M0 5h10" /></svg>
    </button>

    <button
            aria-label={maximized ? "Restaurar" : "Maximizar"}
            onclick={() => window.toggleMaximize()}
    >
        <svg viewBox="0 0 10 10">
            {#if maximized}
                <path d="M.5 2.5h7v7h-7z M2.5 2.5v-2h7v7h-2" />
            {:else}
                <path d="M.5.5h9v9h-9z" />
            {/if}
        </svg>
    </button>

    <button class="stop" aria-label="Fechar" onclick={() => window.close()}>
        <svg viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10" /></svg>
    </button>
</header>

<style>
    .titlebar {
        display: flex;
        height: 32px;
        flex-shrink: 0;
        user-select: none;
        background: transparent;
        color: var(--titlebar-fg, #e8e2e6);
    }

    .drag {
        flex: 1;
        display: flex;
        align-items: center;
        padding-left: 12px;
        font-size: 12px;
    }

    button {
        width: 46px;
        display: grid;
        place-items: center;
        border: 0;
        padding: 0;
        background: transparent;
        color: inherit;
    }

    button:hover {
        background: rgb(255 255 255 / 0.08);
    }

    button:focus-visible {
        outline: 1px solid currentColor;
        outline-offset: -3px;
    }

    .stop:hover {
        background: #c42b1c;
        color: #fff;
    }

    svg {
        width: 10px;
        height: 10px;
        fill: none;
        stroke: currentColor;
    }
</style>