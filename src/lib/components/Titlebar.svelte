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

{#snippet control(label: string, path: string, action: () => void, hover = 'hover:bg-white/8')}
    <button aria-label={label} onclick={action} class="grid w-11.5 place-items-center {hover}">
        <svg viewBox="0 0 10 10" class="size-2.5 fill-none stroke-current"><path d={path} /></svg>
    </button>
{/snippet}

<header class="flex h-8 shrink-0 text-(--titlebar-fg,#e8e2e6) select-none">
    <div class="flex-1" data-tauri-drag-region></div>

    {@render control('Minimizar', 'M0 5h10', () => window.minimize())}
    {@render control(
        maximized ? 'Restaurar' : 'Maximizar',
        maximized ? 'M.5 2.5h7v7h-7z M2.5 2.5v-2h7v7h-2' : 'M.5.5h9v9h-9z',
        () => window.toggleMaximize()
    )}
    {@render control('Fechar', 'M0 0l10 10M10 0L0 10', () => window.close(), 'hover:bg-[#c42b1c] hover:text-white')}
</header>