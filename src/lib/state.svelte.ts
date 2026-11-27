import type { NominatimResponse } from '$/lib/types';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentPosition, type Position } from '@tauri-apps/plugin-geolocation';
import { load, Store } from '@tauri-apps/plugin-store';

export const dialog = $state({
	opened: false,
	title: '',
	description: ''
});

export const openDialog = (title: string, description: string) => {
	dialog.opened = true;
	dialog.title = title;
	dialog.description = description;
};

export const closeDialog = () => {
	dialog.opened = false;
	dialog.title = '';
	dialog.description = '';
};

type AppState = {
	currentLocation: Position | null | undefined;
	townName: string;
	settingsOpened: boolean;
	lastUpdate: number;
};

export const appState = $state<AppState>({
	currentLocation: undefined,
	townName: '',
	settingsOpened: false,
	lastUpdate: Date.now()
});

export const resolvePlaceName = (data: NominatimResponse | null | undefined): string => {
	const addr = data?.address;
	return (
		addr?.town ||
		addr?.city ||
		addr?.village ||
		addr?.municipality ||
		addr?.hamlet ||
		addr?.suburb ||
		addr?.borough ||
		addr?.city_district ||
		addr?.quarter ||
		addr?.neighbourhood ||
		addr?.isolated_dwelling ||
		addr?.locality ||
		addr?.district ||
		addr?.county ||
		addr?.region ||
		addr?.state ||
		data?.name ||
		'Neznámé místo'
	);
};

export const getCurrentLocation = async () => {
	let pos: Position;
	try {
		pos = await getCurrentPosition({
			enableHighAccuracy: true,
			maximumAge: 60000,
			timeout: 10000
		});
	} catch (highAccuracyErr) {
		console.warn(
			'High-accuracy geolocation failed, falling back to network/cached position:',
			highAccuracyErr
		);
		pos = await getCurrentPosition({
			enableHighAccuracy: false,
			maximumAge: 300000,
			timeout: 10000
		});
	}

	appState.currentLocation = pos;

	try {
		const data = await invoke<NominatimResponse>('get_town', {
			lon: pos.coords.longitude,
			lat: pos.coords.latitude
		});
		return resolvePlaceName(data);
	} catch (err) {
		console.error('Failed to resolve town name:', err);
		return 'Neznámé místo';
	}
};

export let settingsStore: Store | null = null;

export type RadarSetting = {
	hours: number;
	playbackSpeed: number;
	waitAfterLastFrame: number;
};

export const getSetting = async (key: 'radar' | 'ir' | 'visIr'): Promise<RadarSetting> => {
	if (!settingsStore) {
		settingsStore = await load('settings.json');
	}

	const saved = await settingsStore.get<Partial<RadarSetting> & { frames?: number }>(key);
	const rawHours = saved?.hours ?? saved?.frames ?? 2;
	const hours = Math.max(1, Math.min(48, Number.isFinite(rawHours) ? rawHours : 2));

	return {
		hours,
		playbackSpeed: saved?.playbackSpeed ?? 1000,
		waitAfterLastFrame: saved?.waitAfterLastFrame ?? 3000
	};
};

export const setSettings = async (key: 'radar' | 'ir' | 'visIr', value?: RadarSetting) => {
	if (!settingsStore) {
		settingsStore = await load('settings.json');
	}

	await settingsStore.set(key, value);
	await settingsStore.save();
};
