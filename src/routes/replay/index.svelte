<script context="module" lang="ts">
    import type { Load } from "@sveltejs/kit";
  
    export const prerender = false;
  
    export const load: Load = async ({ fetch, params }) => {
      console.log(params);
      return {
          status: 200
      }
        const res = await fetch("/api/parse", {
        method: "POST",
        body: JSON.stringify({
          fileName: params.file,
        }),
      });
      if (res.ok) {
        return {
          props: {
            replay: (await res.json()).replay,
          },
        };
      }
      return {
        status: 200,
      };
    };
  </script>
  
  <script lang="ts">
    import type { ReplayFile } from "$lib/types";
    import Analyse from '$lib/Analyse.svelte';
  
    export let replay: ReplayFile;
  </script>
  
  <Analyse {replay} />
  