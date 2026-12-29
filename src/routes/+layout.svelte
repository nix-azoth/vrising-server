<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import '@fontsource/cinzel/600.css';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import background from '#lib/assets/background.jpg';
	import Sidebar from "#lib/components/Sidebar.svelte";
	import Titlebar from "#lib/components/Titlebar.svelte";

	onMount(() => {
		getCurrentWindow().show();
	});

	let { children } = $props();

	const shade = $derived(page.url.pathname === '/' ? 0.1 : 0.78);
</script>

<div
		class="grid grid-cols-[200px_1fr] grid-rows-[100vh] bg-cover bg-center bg-no-repeat"
		style:background-image="linear-gradient(rgb(11 10 16 / {shade}), rgb(11 10 16 / {shade})), url({background})"
>
	<Sidebar />
	<div class="flex min-h-0 min-w-0 flex-col">
		<Titlebar />
		<main class="min-h-0 flex-1 overflow-auto px-8">{@render children()}</main>
	</div>
</div>