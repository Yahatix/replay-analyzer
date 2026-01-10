import tailwindcss from "@tailwindcss/vite";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "rolldown-vite";
import wasmPack from "vite-plugin-wasm-pack";

export default defineConfig({
    plugins: [tailwindcss(), sveltekit(), wasmPack("./wasm-replay-reader")],
});
