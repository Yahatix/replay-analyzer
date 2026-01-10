<script lang="ts">
    import FaPlusCircle from "svelte-icons/fa/FaPlusCircle.svelte";
    import FaMinusCircle from "svelte-icons/fa/FaMinusCircle.svelte";

    import type { ReplayFile, ReplayPlayer } from "$lib/types";
    import { favourites } from "$lib/stores/favourites";

    interface Props {
        replay: ReplayFile;
        player: ReplayPlayer;
    }

    let { replay = $bindable(), player }: Props = $props();

    let isFavourite = $derived(
        player.id ? $favourites.includes(player.id) : false,
    );

    const toggleFavourite = () => {
        if (isFavourite) {
            $favourites = [...$favourites.filter((pID) => pID !== player.id)];
            replay = { ...replay };
            return;
        }
        if (player.id) {
            $favourites = [...$favourites, player.id];
        }
        replay = { ...replay };
    };
</script>

<button
    onclick={toggleFavourite}
    class="h-6 w-6 hover:text-neutral-200"
    title={isFavourite ? "Remove from favourites" : "Add to favourites"}
>
    {#if isFavourite}
        <FaMinusCircle />
    {:else}
        <FaPlusCircle />
    {/if}
</button>
