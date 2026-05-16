<script lang="ts">
	import { CloudRainWindIcon, LocateIcon } from '@lucide/svelte';
	import { appState, getCurrentLocation } from '../state.svelte';
	import Skeleton from './ui/skeleton/skeleton.svelte';
	import { Spinner } from './ui/spinner';

	const getLocation = async () => {
		appState.townName = '';
		appState.townName = await getCurrentLocation();
	};
</script>

<div class="flex items-center gap-2 bg-muted-foreground px-4 py-1">
	<CloudRainWindIcon size={40} />
	<div class="flex h-full flex-col font-bold text-background">
		<span class="text-xl">Meteoservis</span>
		{#if !appState.townName}
			<Skeleton class="my-1 h-4 w-32 bg-gray-300" />
		{:else}
			<span>{appState.townName}</span>
		{/if}
	</div>
	{#if appState.townName}
		<LocateIcon onclick={getLocation} class="ml-auto" size={30} />
	{:else}
		<Spinner class="ml-auto size-7.5" />
	{/if}
</div>
