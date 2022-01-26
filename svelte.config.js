import adapter from "@sveltejs/adapter-vercel";
import preprocess from "svelte-preprocess";
import wasmPack from "vite-plugin-wasm-pack"

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: [
    preprocess({
      postcss: true,
    }),
  ],

  kit: {
    adapter: adapter(),
    target: "#svelte",
    vite: {
      plugins: [
        wasmPack("./wasm-replay-reader"),
      ],
    }
  },
};

export default config;
