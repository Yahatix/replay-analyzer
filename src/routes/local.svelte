<script context="module" lang="ts">
  import type { Load } from "@sveltejs/kit";

  export const load: Load = async ({ fetch }) => {
    const res = await fetch("/api/parse", { method: "GET" });
    if (res.ok) {
      return {
        props: {
          files: (await res.json()).replayFiles,
        },
      };
    }
    return {
      status: 200,
    };
  };
</script>

<script lang="ts">
  export let files = [];
</script>

<div class="flex flex-col-reverse gap-2 justify-center">
  {#each files as file}
    <a href={`/replay/${file}`} class="text-center">{file}</a>
  {/each}
</div>
