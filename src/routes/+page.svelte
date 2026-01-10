<script lang="ts">
    import type { ReplayFile } from "$lib/types";
    import { onMount } from "svelte";
    import { analyzedGames } from "$lib/stores/analyzedGames";
    import init, { parse } from "wasm-replay-reader";
    import Analyse from "$lib/Analyse.svelte";
    import { browser } from "$app/environment";
    import { getUserNames } from "$lib/fetchUserNames.remote";

    let replayFiles: FileList | undefined = $state();
    let replay: ReplayFile | undefined = $state();
    let replayFile: File | undefined = $state();

    $effect.pre(() => {
        replayFile = replayFiles ? replayFiles[0] : undefined;
    });

    onMount(async () => {
        await init();
    });

    const handleSubmit = async () => {
        if (!browser) return;
        replay = undefined;
        if (!replayFile) return;
        // if ($analyzedGames[replayFile.name]) {
        //     replay = $analyzedGames[replayFile.name] as ReplayFile;
        //     return;
        // }

        replay = parse(new Uint8Array(await replayFile.arrayBuffer()));
        if (!replay) return;

        console.log(replay)

        mapUserIdsToUsernames(replay);

        if (!replayFile || !replay) return;
        $analyzedGames[replayFile.name] = replay;
        replay = { ...replay };
    };

    const loadExample = async () => {
        const res = await fetch("/example_replay.json");
        if (res.ok) {
            replay = await res.json();
        }
    };

    const mapUserIdsToUsernames = async (replay: ReplayFile) => {
        const accountIds: string[] = [];
        [
            ...replay.eliminations.map((e) => e.eliminated),
            ...replay.eliminations.map((e) => e.eliminator),
        ].forEach((p) => {
            if (!p.is_bot && p.id && !accountIds.includes(p.id))
                accountIds.push(p.id);
        });

        const accounts = await getUserNames(accountIds);
        accounts.forEach((account) => {
            replay?.eliminations.forEach((e) => {
                if (e.eliminated.id === account.id)
                    e.eliminated.name =
                        account.displayName ||
                        account.externalAuths[0].externalDisplayName;

                if (e.eliminator.id === account.id)
                    e.eliminator.name =
                        account.displayName ||
                        account.externalAuths[0].externalDisplayName;
            });
        });
    };
</script>

<button
    onclick={() =>
        navigator.clipboard.writeText(
            "%localappdata%/FortniteGame/Saved/Demos",
        )}
    class="mb-2">Click to copy replay folder path</button
>
<button onclick={loadExample}>Load example replay</button>
<form class="flex flex-col gap-2">
    <label for="file">Choose replay file:</label>
    <input
        bind:files={replayFiles}
        type="file"
        name="replay_file"
        accept=".replay"
        class="border rounded w-min p-2"
        onchange={handleSubmit}
    />
</form>

{#if replay}
    <Analyse bind:replay />
{/if}
