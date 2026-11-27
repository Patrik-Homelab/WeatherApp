<script lang="ts">
	import { onMount } from 'svelte';
	import { appState, getSetting, setSettings, type RadarSetting } from '../state.svelte';
	import { hoursToFrames } from '../utils';
	import { Button } from './ui/button';
	import * as Card from './ui/card';
	import { Separator } from './ui/separator';
	import { Slider } from './ui/slider';

	let radar = $state<RadarSetting>();
	let ir = $state<RadarSetting>();
	let visIr = $state<RadarSetting>();

	onMount(async () => {
		radar = await getSetting('radar');
		ir = await getSetting('ir');
		visIr = await getSetting('visIr');
	});

	const save = async () => {
		await Promise.all([
			setSettings('radar', radar),
			setSettings('ir', ir),
			setSettings('visIr', visIr)
		]);
		appState.lastUpdate = Date.now();
		appState.settingsOpened = false;
	};
</script>

{#if radar && ir && visIr}
	<div class="fixed inset-0 z-50 flex h-full w-full items-center justify-center bg-black/50">
		<Card.Root class="h-auto w-[80%]">
			<Card.Header>
				<Card.Title>Nastavení</Card.Title>
			</Card.Header>
			<Card.Content class="max-h-125 overflow-y-auto">
				<h2 class="text-lg font-bold">Délka historie</h2>
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Radar</h3>
					<Slider type="single" bind:value={radar.hours} min={1} max={48} />
					{hoursToFrames(radar.hours, 'radar')}x 10 minutových snímků do minulosti ({radar.hours.toFixed(
						1
					)} hodin)
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Infračervené snímky</h3>
					<Slider type="single" bind:value={ir.hours} min={1} max={48} />
					{hoursToFrames(ir.hours, 'ir')}x 15 minutových snímků do minulosti ({ir.hours.toFixed(1)} hodin)
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Viditelné snímky</h3>
					<Slider type="single" bind:value={visIr.hours} min={1} max={48} />
					{hoursToFrames(visIr.hours, 'visIr')}x 15 minutových snímků do minulosti ({visIr.hours.toFixed(
						1
					)} hodin)
				</div>

				<h2 class="mt-8 text-lg font-bold">Rychlost přehrávání</h2>
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Radar</h3>
					<Slider type="single" bind:value={radar.playbackSpeed} min={250} max={5000} step={100} />
					{(1000 / radar.playbackSpeed).toFixed(1)} snímků za sekundu
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Infračervené snímky</h3>
					<Slider type="single" bind:value={ir.playbackSpeed} min={100} max={5000} step={100} />
					{(1000 / ir.playbackSpeed).toFixed(1)} snímků za sekundu
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Viditelné snímky</h3>
					<Slider type="single" bind:value={visIr.playbackSpeed} min={500} max={5000} step={100} />
					{(1000 / visIr.playbackSpeed).toFixed(1)} snímků za sekundu
				</div>

				<h2 class="mt-8 text-lg font-bold">Prodleva po posledním snímku</h2>
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Radar</h3>
					<Slider
						type="single"
						bind:value={radar.waitAfterLastFrame}
						min={1000}
						max={10000}
						step={1000}
					/>
					{radar.waitAfterLastFrame / 1000} sekund po zobrazení posledního snímku se přestane přehrávat
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Infračervené snímky</h3>
					<Slider
						type="single"
						bind:value={ir.waitAfterLastFrame}
						min={1000}
						max={10000}
						step={1000}
					/>
					{ir.waitAfterLastFrame / 1000} sekund po zobrazení posledního snímku se přestane přehrávat
				</div>
				<Separator class="my-4" />
				<div class="flex flex-col gap-4">
					<h3 class="font-semibold">Viditelné snímky</h3>
					<Slider
						type="single"
						bind:value={visIr.waitAfterLastFrame}
						min={1000}
						max={10000}
						step={1000}
					/>
					{visIr.waitAfterLastFrame / 1000} sekund po zobrazení posledního snímku se přestane přehrávat
				</div>
			</Card.Content>
			<Card.Footer class="gap-2">
				<Button
					variant="destructive"
					class="flex-1"
					onclick={() => (appState.settingsOpened = false)}
				>
					Zrušit
				</Button>
				<Button variant="default" class="flex-1" onclick={save}>Uložit</Button>
			</Card.Footer>
		</Card.Root>
	</div>
{/if}
