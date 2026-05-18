<script lang="ts">
	import Header from '$/lib/components/header.svelte';
	import Settings from '$/lib/components/settings.svelte';
	import { appState } from '$/lib/state.svelte';
	import { ModeWatcher } from 'mode-watcher';
	import './layout.css';

	const { children } = $props();
</script>

<ModeWatcher />

<main class="flex h-full min-h-screen w-full flex-col bg-background pt-14 text-foreground">
	<Header />
	{@render children()}
	{#if appState.settingsOpened}
		<Settings />
	{/if}
</main>
