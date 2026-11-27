export interface NominatimAddress {
	'ISO3166-2-lvl4'?: string;
	'ISO3166-2-lvl5'?: string;
	city?: string;
	town?: string;
	village?: string;
	hamlet?: string;
	suburb?: string;
	borough?: string;
	city_district?: string;
	quarter?: string;
	neighbourhood?: string;
	isolated_dwelling?: string;
	locality?: string;
	district?: string;
	road?: string;
	country?: string;
	country_code?: string;
	county?: string;
	house_number?: string;
	municipality?: string;
	postcode?: string;
	region?: string;
	state?: string;
}

export interface NominatimResponse {
	address?: NominatimAddress;
	addresstype: string;
	/** Array representing [southLat, northLat, westLon, eastLon] */
	boundingbox: [string, string, string, string];
	class: string;
	display_name: string;
	importance: number;
	lat: string;
	licence: string;
	lon: string;
	name?: string;
	osm_id: number;
	osm_type: string;
	place_id: number;
	place_rank: number;
	type: string;
	error?: string;
}
