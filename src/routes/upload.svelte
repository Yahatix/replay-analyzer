<script lang="ts">
  import Analyse from "$lib/Analyse.svelte";

  let replay;
  let replayFiles;
  $: replayFile = replayFiles ? replayFiles[0] : undefined;
  $: console.log(replayFile);

  const handleSubmit = async (event: SubmitEvent) => {
    const data = new FormData();
    data.append("replay_file", replayFile);
    await fetch("/api/parse2", {
      method: "Post",
      body: data,
    })
      .then(async (res) => {
        if (res.ok) {
          return await res.json();
        }
      })
      .then((res) => replay = res.replay);
  };
</script>

<button
  on:click={() =>
    navigator.clipboard.writeText("%localappdata%/FortniteGame/Saved/Demos")}
  class="mb-2">Click to copy replay folder path</button
>
<form class="flex flex-col gap-2" on:submit|preventDefault={handleSubmit}>
  <label for="file">Choose file to upload</label>
  <input
    type="file"
    name="replay_file"
    accept=".replay"
    bind:files={replayFiles}
    class="border rounded w-min p-2"
  />
  <button class="border rounded w-min p-2">Submit</button>
</form>

{#if replay}
  <Analyse {replay} />
{/if}
