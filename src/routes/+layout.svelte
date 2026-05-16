<script lang="ts">
	import Header from '$/lib/components/ui/header.svelte';
	import { ModeWatcher } from 'mode-watcher';
	import './layout.css';

	const { children } = $props();
</script>

<ModeWatcher />

<main class="flex h-full min-h-screen w-full flex-col bg-background pt-14 text-foreground">
	<Header />
	{@render children()}
</main>
