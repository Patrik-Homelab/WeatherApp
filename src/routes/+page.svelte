<script lang="ts">
	import Player from '$/lib/components/player.svelte';
	import SatellitePlayer from '$/lib/components/satellite-player.svelte';
	import * as Alert from '$/lib/components/ui/alert';
	import { Spinner } from '$/lib/components/ui/spinner';
	import { appState, getCurrentLocation } from '$/lib/state.svelte';
	import { formatDate } from '$/lib/utils';
	import { CircleAlertIcon } from '@lucide/svelte';
	import { checkPermissions, requestPermissions } from '@tauri-apps/plugin-geolocation';
	import { onMount } from 'svelte';

	const location = async () => {
		try {
			let perms = await checkPermissions();
			if (perms.location === 'prompt' || perms.location === 'prompt-with-rationale') {
				perms = await requestPermissions(['location']);
			}
			if (perms.location !== 'granted') {
				appState.currentLocation = null;
				return;
			}

			appState.townName = await getCurrentLocation();
			appState.lastUpdate = Date.now();
		} catch (err) {
			console.error('Failed to acquire location:', err);
			appState.currentLocation = null;
		}
	};

	onMount(() => {
		location();
	});
</script>

{#if appState.currentLocation === undefined}
	<div class="flex flex-1 items-center justify-center">
		<div class="flex items-center gap-2">
			<Spinner /> Zjišťuji aktuální polohu...
		</div>
	</div>
{:else if appState.currentLocation === null}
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
	<h3 class="mb-4 font-bold">Naposledy aktualizováno: {formatDate(appState.lastUpdate, true)}</h3>
	{#key appState.lastUpdate}
		<Player />
		<SatellitePlayer
			title="Satelitní snímky Evropy"
			description="Rozložení oblačnosti změřené družicí Meteosat v infračerveném spektru"
			product="ir108"
		/>

		<SatellitePlayer
			title="Satelitní VIS/IR snímky ČR"
			description="Kompozitní HRV a IR10.8 snímky identifikující nízkou oblačnost a mlhu (pouze během dne)."
			product="vis-ir"
		/>
	{/key}
{/if}
