<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import { onDestroy, onMount } from 'svelte';
	import { appState } from '../state.svelte';

	let frames = $state<[string, string][]>([]);
	let currentIndex = $state(0);
	let interval: ReturnType<typeof setInterval>;

	const rad2deg = 180.0 / Math.PI;
	const RZEME = 6378.137;
	const geogr_x0 = 1265.0;
	const geogr_y0 = 6812.0;
	const geogr_scale = 1.5557;

	const img_cols = 680.0;
	const img_rows = 460.0;

	let markerCoords = $derived.by(() => {
		if (!appState.currentLocation?.coords.longitude || !appState.currentLocation?.coords.latitude)
			return null;

		const lat = appState.currentLocation.coords.latitude / rad2deg;
		const lon = appState.currentLocation.coords.longitude / rad2deg;

		let x = RZEME * lon;
		let y = RZEME * Math.log((Math.sin(lat) + 1) / Math.cos(lat));

		x = (x - geogr_x0) / geogr_scale;
		y = (geogr_y0 - y) / geogr_scale;

		const pctX = (x / img_cols) * 100;
		const pctY = (y / img_rows) * 100;

		return { x: pctX, y: pctY };
	});

	onMount(async () => {
		try {
			// Fetch the sequence from our new Rust command
			frames = await invoke<[string, string][]>('fetch_radar_sequence');

			console.log(frames);

			if (frames.length > 0) {
				// Play animation at 500ms per frame
				interval = setInterval(() => {
					currentIndex = (currentIndex + 1) % frames.length;
				}, 500);
			}
		} catch (error) {
			console.error('Failed to load radar sequence:', error);
		}
	});

	onDestroy(() => {
		if (interval) clearInterval(interval);
	});
</script>

<div class="mb-8 flex flex-col">
	<h2 class="mb-1 text-xl font-semibold text-white">Radarové snímky ČR</h2>
	<p class="mb-2 text-sm leading-tight text-gray-300">
		Rozložení srážkové oblačnosti změřené radary CHMÚ
	</p>

	<p class="mb-2 text-xs text-sky-400">
		Snímek: {frames.length > 0 ? `${currentIndex + 1} / ${frames.length}` : 'Načítání...'}
	</p>

	<div
		class="relative aspect-680/460 w-full overflow-hidden rounded-sm border border-neutral-800 bg-neutral-900"
	>
		<img
			src="https://intranet.chmi.cz/files/portal/docs/meteo/rad/inca-cz/und/pacz2gmaps6.oro_col_40med.jpg"
			class="absolute inset-0 z-0 h-full w-full object-contain opacity-80"
			alt="Topography"
		/>
		<img
			src="https://intranet.chmi.cz/files/portal/docs/meteo/rad/inca-cz/und/pacz2gmaps6.borders5.und.png"
			class="absolute inset-0 z-20 h-full w-full object-contain opacity-90"
			alt="Borders Overlay"
		/>

		{#if frames.length > 0}
			<img
				src={frames[currentIndex][0]}
				class="absolute inset-0 z-10 h-full w-full object-contain opacity-80"
				alt="Radar Frame"
			/>
		{/if}

		{#if markerCoords}
			<div
				class="pointer-events-none absolute z-30 -translate-x-1/2 -translate-y-1/2"
				style="left: {markerCoords.x}%; top: {markerCoords.y}%;"
			>
				<div class="relative flex h-6 w-6 items-center justify-center">
					<div class="absolute h-[2px] w-6 rounded-full bg-red-500 shadow-md"></div>
					<div class="absolute h-6 w-[2px] rounded-full bg-red-500 shadow-md"></div>
					<div
						class="absolute h-2 w-2 animate-ping rounded-full border-2 border-white bg-transparent"
					></div>
				</div>
			</div>
		{/if}
	</div>

	<p class="mt-1 text-xs font-medium text-gray-400">© Český hydrometeorologický ústav</p>
</div>
