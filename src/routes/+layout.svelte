<script lang="ts">
    import {onMount} from "svelte";
    import {getCurrentWindow} from "@tauri-apps/api/window";

    onMount(() => {
        getCurrentWindow().show()
    });

    let { children } = $props();
</script>

<main>
    {@render children()}
</main>