<script lang="ts">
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
	<div class="flex h-full w-full items-center justify-center">
		<div class="h-16 w-16 animate-spin rounded-full border-t-2 border-b-2 border-white"></div>
	</div>
{:else if currentLocation === null}{/if}
