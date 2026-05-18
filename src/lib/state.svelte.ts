import type { NominatimResponse } from '$/lib/types';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentPosition, type Position } from '@tauri-apps/plugin-geolocation';
import { load } from '@tauri-apps/plugin-store';
import { hoursToFrames } from './utils';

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

export const getCurrentLocation = async () => {
	const pos = await getCurrentPosition({
		enableHighAccuracy: true,
		maximumAge: 0,
		timeout: 10000
	});
	appState.currentLocation = pos;

	try {
		const data = await invoke<NominatimResponse>('get_town', {
			lon: appState.currentLocation!.coords.longitude,
			lat: appState.currentLocation!.coords.latitude
		});
		return data.address.town || data.address.city || 'Neznámé místo';
	} catch (err) {
		console.error(err);
		return 'Neznámé místo';
	}
};

export const settingsStore = await load('settings.json');

type RadarSetting = {
	frames: number;
	playbackSpeed: number;
	waitAfterLastFrame: number;
};

export const getSetting = async (key: 'radar' | 'ir' | 'visIr') => {
	return (
		(await settingsStore.get<RadarSetting>(key)) || {
			frames: hoursToFrames(1, key),
			playbackSpeed: 1000,
			waitAfterLastFrame: 3000
		}
	);
};
