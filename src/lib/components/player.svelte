<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import panzoom from 'panzoom';
	import { onDestroy, onMount } from 'svelte';
	import { appState, getSetting, type RadarSetting } from '../state.svelte';
	import { formatDate, hoursToFrames } from '../utils';

	let frames = $state<[string, string][]>([]);
	let currentIndex = $state(0);
	let loading = $state(true);
	let error = $state(false);
	let destroyed = false;
	let interval: ReturnType<typeof setTimeout> | undefined;

	// Fullscreen state
	let isFullscreen = $state(false);

	const rad2deg = 180.0 / Math.PI;
	const RZEME = 6378.137;
	const geogr_x0 = 1254.611075;
	const geogr_y0 = 6702.388925;
	const geogr_scale = 1.5557;

	const img_cols = 680.0;
	const img_rows = 460.0;
	const img_sideviews_size = 82.0;

	let markerCoords = $derived.by(() => {
		if (
			appState.currentLocation?.coords.longitude == null ||
			appState.currentLocation?.coords.latitude == null
		)
			return null;

		const lat = appState.currentLocation.coords.latitude / rad2deg;
		const lon = appState.currentLocation.coords.longitude / rad2deg;

		let x = RZEME * lon;
		let y = RZEME * Math.log((Math.sin(lat) + 1) / Math.cos(lat));

		x = (x - geogr_x0) / geogr_scale;
		y = (geogr_y0 - y) / geogr_scale;

		y = y + img_sideviews_size;

		const pctX = (x / img_cols) * 100;
		const pctY = (y / img_rows) * 100;

		return { x: pctX, y: pctY };
	});

	// Svelte Action for hooking up the panzoom library
	function pinchZoom(node: HTMLElement) {
		const instance = panzoom(node, {
			bounds: true, // Prevents dragging the map entirely off-screen
			boundsPadding: 1,
			minZoom: 1, // Prevents zooming out smaller than the container
			maxZoom: 10,
			zoomDoubleClickSpeed: 1
		});
		return {
			destroy() {
				instance.dispose();
			}
		};
	}

	let settings = $state<RadarSetting>();

	const forwardFrame = () => {
		if (destroyed || !settings || frames.length <= 1) return;
		currentIndex = (currentIndex + 1) % frames.length;

		//if last frame reached, wait for the specified playback speed before looping back to the start
		interval = setTimeout(
			forwardFrame,
			currentIndex === frames.length - 1 ? settings.waitAfterLastFrame : settings.playbackSpeed
		);
	};

	onMount(async () => {
		try {
			settings = await getSetting('radar');
			const loadedFrames = await invoke<[string, string][]>('fetch_radar_sequence', {
				frameCount: hoursToFrames(settings.hours, 'radar')
			});
			if (destroyed) return;

			currentIndex = 0;
			frames = loadedFrames;

			if (frames.length > 1) {
				interval = setTimeout(forwardFrame, settings.playbackSpeed);
			}
		} catch (err) {
			console.error('Failed to load radar sequence:', err);
			if (!destroyed) {
				error = true;
			}
		} finally {
			if (!destroyed) {
				loading = false;
			}
		}
	});

	onDestroy(() => {
		destroyed = true;
		if (interval) clearTimeout(interval);
	});
</script>

<div class="mb-8 flex flex-col">
	<h2 class="mb-1 text-xl font-semibold text-white">Radarové snímky ČR</h2>
	<p class="mb-2 text-sm leading-tight text-gray-300">
		Rozložení srážkové oblačnosti změřené radary CHMÚ
	</p>

	{#if loading}
		<p class="mb-2 text-base text-sky-400">Načítání...</p>
	{:else if error}
		<p class="mb-2 text-base text-red-400">Nepodařilo se načíst radarové snímky</p>
	{:else if frames.length === 0}
		<p class="mb-2 text-base text-muted-foreground">Žádné snímky nejsou k dispozici</p>
	{:else}
		<p class="mb-2 text-base text-sky-400">{formatDate(Number(frames[currentIndex][1]))}</p>
	{/if}

	<div
		class="relative aspect-680/460 w-full overflow-hidden bg-neutral-900 {isFullscreen
			? ''
			: 'rounded-sm border border-neutral-800'}"
	>
		<div use:pinchZoom class="relative h-full w-full origin-top-left touch-none">
			<img
				src="https://produkty.chmi.cz/radar/und/pacz2gmaps6.oro_col2sharp40.jpg"
				class="pointer-events-none absolute inset-0 z-0 h-full w-full object-cover opacity-80"
				alt="Topography"
			/>
			<img
				src="https://produkty.chmi.cz/radar/und/pacz2gmaps6.und.015.hranice2px_4b.png"
				class="pointer-events-none absolute inset-0 z-20 h-full w-full object-cover opacity-90"
				alt="Borders Overlay"
			/>
			<img
				src="https://produkty.chmi.cz/radar/und/pacz2gmaps6.und3.png"
				class="pointer-events-none absolute inset-0 z-20 h-full w-full object-cover opacity-90"
				alt="Town names overlay"
			/>

			{#if frames.length > 0}
				<img
					src={frames[currentIndex][0]}
					class="pointer-events-none absolute inset-0 z-10 h-full w-full object-cover opacity-80"
					alt="Radar Frame"
				/>
			{/if}

			{#if markerCoords}
				<div class="pointer-events-none absolute inset-0 z-30">
					<div
						class="absolute right-4 left-4 h-px bg-red-500 shadow-md"
						style="top: {markerCoords.y}%;"
					></div>
					<div
						class="absolute top-4 bottom-4 w-px bg-red-500 shadow-md"
						style="left: {markerCoords.x}%;"
					></div>
				</div>
			{/if}
		</div>
	</div>

	<p class="mt-1 text-xs font-medium text-gray-400">© Český hydrometeorologický ústav</p>
</div>
