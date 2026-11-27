<script lang="ts">
	import { invoke } from '@tauri-apps/api/core';
	import panzoom from 'panzoom';
	import { onDestroy, onMount } from 'svelte';
	import { appState, getSetting, type RadarSetting } from '../state.svelte';
	import { formatDate, hoursToFrames } from '../utils';

	interface Props {
		title: string;
		description: string;
		product: string; // 'ir108' or 'vis-ir'
	}

	const { title, description, product }: Props = $props();

	let frames = $state<[string, string][]>([]);
	let currentIndex = $state(0);
	let loading = $state(true);
	let error = $state(false);
	let destroyed = false;
	let interval: ReturnType<typeof setTimeout> | undefined;
	let isFullscreen = $state(false);
	let settings = $state<RadarSetting>();

	const clampUnit = (v: number) => Math.max(-1, Math.min(1, v));

	let markerCoords = $derived.by(() => {
		if (
			appState.currentLocation?.coords.longitude == null ||
			appState.currentLocation?.coords.latitude == null
		)
			return null;

		const lat = appState.currentLocation.coords.latitude;
		const lon = appState.currentLocation.coords.longitude;

		// EXACT 1:1 Translation of JSMSGView Gnomonic Math (produkty.chmi.cz/druzice)
		const rad2deg = 180.0 / Math.PI;
		const RZEME = 6378.144;
		const geogr_lat0 = 50.008 / rad2deg;
		const geogr_lon0 = 14.447 / rad2deg;
		const geogr_x0 = 531.0;
		const geogr_y0 = 404.0;
		const img_cols = 1160.0;
		const img_rows = 800.0;

		let lam2 = -1.0 * (lon / rad2deg);
		let fi2 = lat / rad2deg;
		let lam1 = -1.0 * geogr_lon0;
		let fi1 = geogr_lat0;

		let s = Math.sin(fi2) * Math.sin(fi1) + Math.cos(fi2) * Math.cos(fi1) * Math.cos(lam2 - lam1);
		let del = Math.acos(clampUnit(s));
		let s_next = Math.sin(fi2) - Math.sin(fi1) * s;
		let r = Math.cos(fi1) * Math.sin(del);

		if (r !== 0) {
			s_next = s_next / r;
		} else {
			s_next = 0;
		}

		let az = Math.acos(clampUnit(s_next));
		let dlam = lam2 - lam1;

		// Fixes the East/West Azimuth flip
		if (lam2 > lam1 && dlam < Math.PI) {
			az = 2.0 * Math.PI - az;
		}

		let psi = del;
		let alfa = az;
		let x = 0;
		let y = 0;

		if (psi < Math.PI / 2.0) {
			let ro = Math.tan(psi);
			x = ro * Math.sin(alfa);
			y = ro * Math.cos(alfa);
		}

		x = geogr_x0 + x * RZEME;
		y = geogr_y0 - y * RZEME;

		return {
			pctX: (x / img_cols) * 100,
			pctY: (y / img_rows) * 100
		};
	});

	function pinchZoom(node: HTMLElement) {
		const instance = panzoom(node, {
			bounds: true,
			boundsPadding: 1,
			minZoom: 1,
			maxZoom: 10,
			zoomDoubleClickSpeed: 1
		});
		return {
			destroy() {
				instance.dispose();
			}
		};
	}

	const forwardFrame = () => {
		if (destroyed || !settings || frames.length <= 1) return;
		currentIndex = (currentIndex + 1) % frames.length;

		interval = setTimeout(
			forwardFrame,
			currentIndex === frames.length - 1 ? settings.waitAfterLastFrame : settings.playbackSpeed
		);
	};

	onMount(async () => {
		try {
			settings = await getSetting(product === 'ir108' ? 'ir' : 'visIr');
			// Pass 'ir108' or 'vis-ir' to Rust
			const loadedFrames = await invoke<[string, string][]>('fetch_satellite_sequence', {
				product,
				frameCount: hoursToFrames(settings.hours, product === 'ir108' ? 'ir' : 'visIr')
			});
			if (destroyed) return;

			currentIndex = 0;
			frames = loadedFrames;

			if (frames.length > 1) {
				interval = setTimeout(forwardFrame, settings.playbackSpeed);
			}
		} catch (err) {
			console.error('Failed to load sat sequence:', err);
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
	<h2 class="mb-1 text-xl font-semibold text-white">{title}</h2>
	<p class="mb-2 text-sm leading-tight text-gray-300">{description}</p>

	{#if loading}
		<p class="mb-2 text-base text-sky-400">Načítání...</p>
	{:else if error}
		<p class="mb-2 text-base text-red-400">Nepodařilo se načíst satelitní snímky</p>
	{:else if frames.length === 0}
		<p class="mb-2 text-base text-muted-foreground">Žádné snímky nejsou k dispozici</p>
	{:else}
		<p class="mb-2 text-base text-sky-400">{formatDate(Number(frames[currentIndex][1]))}</p>
	{/if}

	<div
		class="relative aspect-1160/800 w-full overflow-hidden bg-neutral-900 {isFullscreen
			? ''
			: 'rounded-sm border border-neutral-800'}"
	>
		<div use:pinchZoom class="relative h-full w-full origin-top-left touch-none">
			<img
				src="https://produkty.chmi.cz/druzice/und/msgcz-1160x800.und.010.hranice.png"
				class="pointer-events-none absolute inset-0 z-20 h-full w-full object-cover opacity-90"
				alt=""
			/>

			{#if frames.length > 0}
				<img
					src={frames[currentIndex][0]}
					class="pointer-events-none absolute inset-0 z-10 h-full w-full object-cover"
					alt=""
				/>
			{/if}

			{#if markerCoords}
				<div class="pointer-events-none absolute inset-0 z-30">
					<div
						class="absolute right-4 left-4 h-px bg-red-500 shadow-md"
						style="top: {markerCoords.pctY}%;"
					></div>
					<div
						class="absolute top-4 bottom-4 w-px bg-red-500 shadow-md"
						style="left: {markerCoords.pctX}%;"
					></div>
				</div>
			{/if}
		</div>
	</div>
	<p class="mt-1 text-xs font-medium text-gray-400">© Český hydrometeorologický ústav</p>
</div>
