import { writable } from "svelte/store";
import { browser } from "$app/environment";

export const favourites = writable<string[]>(
    browser ? JSON.parse(localStorage.getItem("favourites") ?? "[]") : [],
);

if (browser) {
    favourites.subscribe(
        (val) => (localStorage.favourites = JSON.stringify(val)),
    );
}
