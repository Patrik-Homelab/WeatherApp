<script lang="ts">
	import * as Alert from '$/lib/components/ui/alert';
	import { Spinner } from '$/lib/components/ui/spinner';
	import { CircleAlertIcon } from '@lucide/svelte';
	import {
		checkPermissions,
		getCurrentPosition,
		requestPermissions,
		type Position
	} from '@tauri-apps/plugin-geolocation';
	import { onMount } from 'svelte';

	let currentLocation = $state<Position | null>();

	const location = async () => {
		let prompt = await checkPermissions();
		if (prompt.location === 'prompt') {
			prompt = await requestPermissions(['location']);
			if (prompt.location !== 'granted') {
				currentLocation = null;
				return;
			}
		}

		const pos = await getCurrentPosition({
			enableHighAccuracy: true,
			maximumAge: 0,
			timeout: 10000
		});
		currentLocation = pos;
	};

	onMount(() => {
		location();
	});
</script>

{#if currentLocation === undefined}
	<div class="flex flex-1 items-center justify-center">
		<div class="flex items-center gap-2">
			<Spinner /> Zjišťuji aktuální polohu...
		</div>
	</div>
{:else if currentLocation === null}
	<div class="flex flex-1 items-center justify-center">
		<Alert.Root variant="destructive">
			<CircleAlertIcon />
			<Alert.Title>Nepovedlo se získat polohu</Alert.Title>
			<Alert.Description>
				<p>Zkontrolujte, zda jste v nastavení povolili přístup k poloze.</p>
				<p>
					Pokud jste povolili přístup k poloze, zkontrolujte, zda máte zapnuté zjišťování polohy v
					systému.
				</p>
			</Alert.Description>
		</Alert.Root>
	</div>
{:else}
	{JSON.stringify(currentLocation)}
{/if}
