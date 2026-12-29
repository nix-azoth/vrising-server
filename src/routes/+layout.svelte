<script lang="ts">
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

<div class="app" style:background-image="linear-gradient(rgb(11 10 16 / {shade}), rgb(11 10 16 / {shade})), url({background})">
	<Sidebar />
	<div class="content">
		<Titlebar />
		<main>{@render children()}</main>
	</div>
</div>

<style>
	:global(:root) {
		--night: #0b0a10;
		--crimson: #a3162e;
		--silver: #cfe0f2;
		--muted: #9a96a6;
		--font-heading: 'Cinzel', serif;
	}

	:global(h1) {
		font-family: var(--font-heading);
		font-weight: 600;
	}

	:global(body) {
		margin: 0;
		overflow: hidden;
		background: var(--night);
		color: var(--silver);
		font-family: 'Segoe UI', system-ui, sans-serif;
	}

	.app {
		display: grid;
		grid-template-columns: 200px 1fr;
		grid-template-rows: 100vh;
		background-size: cover;
		background-position: center;
		background-repeat: no-repeat;
	}

	.content {
		display: flex;
		flex-direction: column;
		min-width: 0;
		min-height: 0;
	}

	main {
		padding: 0 32px;
		flex: 1;
		min-height: 0;
		overflow: auto;
	}
</style>