<script lang="ts">
	import { ModeWatcher } from 'mode-watcher';
	import './layout.css';

	const { children } = $props();
</script>

<ModeWatcher />

<main class="h-full min-h-screen w-full bg-background text-foreground">
	{@render children()}
</main>
