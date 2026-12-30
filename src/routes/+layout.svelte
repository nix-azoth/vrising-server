<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import '@fontsource/cinzel/600.css';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import background from '#lib/assets/background.jpg';
	import Sidebar from '#lib/components/Sidebar.svelte';
	import Titlebar from '#lib/components/Titlebar.svelte';
	import { listen } from '@tauri-apps/api/event';
	import { goto } from '$app/navigation';
	import { invoke } from '@tauri-apps/api/core';
	import { links } from '#lib/api/navigation.ts';

	onMount(() => {
		getCurrentWindow().show();

		const unlisten = listen<string>('navigate', (event) => goto(event.payload));
		const pages = links.map(({ href, label }) => ({ route: href, label }));
		invoke('set_tray_pages', { pages });

		return () => {
			unlisten.then((stop) => stop());
		};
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
