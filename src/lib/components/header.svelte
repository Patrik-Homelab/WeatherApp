<script lang="ts">
	import {
		CloudRainWindIcon,
		EllipsisVerticalIcon,
		LocateIcon,
		RefreshCwIcon,
		SettingsIcon
	} from '@lucide/svelte';
	import { appState, getCurrentLocation } from '../state.svelte';
	import * as DropdownMenu from './ui/dropdown-menu';
	import Skeleton from './ui/skeleton/skeleton.svelte';
	import { Spinner } from './ui/spinner';

	const getLocation = async () => {
		const previousTown = appState.townName;
		appState.townName = '';
		try {
			appState.townName = await getCurrentLocation();
		} catch (err) {
			console.error('Failed to refresh current location:', err);
			appState.townName = previousTown || 'Neznámé místo';
		}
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
	<DropdownMenu.Root>
		<DropdownMenu.Trigger>
			{#snippet child({ props })}
				<EllipsisVerticalIcon {...props} size={30} />
			{/snippet}
		</DropdownMenu.Trigger>
		<DropdownMenu.Content class="w-56" align="start">
			<DropdownMenu.Group>
				<DropdownMenu.Item
					onclick={() => {
						appState.lastUpdate = Date.now();
					}}><RefreshCwIcon /> Obnovit</DropdownMenu.Item
				>
				<DropdownMenu.Item onclick={() => (appState.settingsOpened = true)}
					><SettingsIcon /> Nastavení</DropdownMenu.Item
				>
			</DropdownMenu.Group>
		</DropdownMenu.Content>
	</DropdownMenu.Root>
</div>
