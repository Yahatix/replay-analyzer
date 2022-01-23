<script lang="ts">
  import Analyse from "$lib/Analyse.svelte";
  import type { ReplayFile } from "$lib/types";
  import { onMount } from "svelte";
  import init, { parse } from "wasm-replay-reader";

  let replay: ReplayFile;
  let replayFiles;
  let replayFile: File;
  $: replayFile = replayFiles ? replayFiles[0] : undefined;

  onMount(async () => {
    await init();
  });

  const handleSubmit = async () => {
    replay = JSON.parse(parse(new Uint8Array(await replayFile.arrayBuffer())));

    const accountIds: string[] = [];
    [
      ...replay.eliminations.map((e) => e.eliminated),
      ...replay.eliminations.map((e) => e.eliminator),
    ].forEach((p) => {
      if (!p.isBot && p.id && !accountIds.includes(p.id)) accountIds.push(p.id);
    });

    await fetch("/api/fetchUserNames", {
      method: "post",
      body: JSON.stringify(accountIds),
    })
      .then(async (res) => (await res.json()).accounts)
      .then((accounts) => {
        replay.playerNames = accounts
        accounts.forEach((a) => {
          replay.eliminations.forEach((e) => {
            if (e.eliminated.id === a.id)
              e.eliminated.name =
                a.displayName || a.externalAuths[0].externalDisplayName;
            if (e.eliminator.id === a.id)
              e.eliminator.name =
                a.displayName || a.externalAuths[0].externalDisplayName;
          });
        });
      })
      .then(() => {
        replay = { ...replay };
      });
  };
</script>

<button
  on:click={() =>
    navigator.clipboard.writeText("%localappdata%/FortniteGame/Saved/Demos")}
  class="mb-2">Click to copy replay folder path</button
>
<form class="flex flex-col gap-2">
  <label for="file">Choose replay file:</label>
  <input
    type="file"
    name="replay_file"
    accept=".replay"
    bind:files={replayFiles}
    class="border rounded w-min p-2"
    on:change={handleSubmit}
  />
</form>

{#if replay}
  <Analyse {replay} />
{/if}
