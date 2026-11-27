import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
	return twMerge(clsx(inputs));
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChild<T> = T extends { child?: any } ? Omit<T, 'child'> : T;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type WithoutChildren<T> = T extends { children?: any } ? Omit<T, 'children'> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };

export const formatDate = (date: Date | number | string, seconds?: boolean) => {
	const d = new Date(date);

	return d.toLocaleString('cs-CZ', {
		day: '2-digit',
		month: '2-digit',
		year: '2-digit',
		hour: '2-digit',
		minute: '2-digit',
		...(seconds ? { second: '2-digit' } : {})
	});
};

export const hoursToFrames = (hours: number, type: 'radar' | 'ir' | 'visIr') => {
	const framesPerHour = type === 'radar' ? 6 : 4; // Radar má snímky každých 10 minut (6/h), IR a VisIR každých 15 minut (4/h)
	return Math.max(1, Math.round(hours * framesPerHour));
};
