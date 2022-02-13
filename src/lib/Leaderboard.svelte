<script lang="ts">
  import type { ReplayElimination } from "./types";
  import { favourites } from "./favourites";

  export let finishes: ReplayElimination[];

  $: killers = [
    ...finishes.reduce((acc, curr) => {
      const key = `${curr.eliminator.name},${curr.eliminator.id}`;
      if (!acc.has(key)) {
        acc.set(key, 0);
      }
      acc.set(key, acc.get(key) + 1);

      return acc;
    }, new Map<string, number>()),
  ].sort((a, b) => b[1] - a[1]);
</script>

<div class="flex flex-col items-center">
  <h2 class="text-xl text-center mb-2 font-bold">Leaderboard:</h2>
  {#each killers as killer, index}
    {@const [name, id] = killer[0].split(",")}
    {@const isFavourite = $favourites.includes(id)}
    <div
      class="flex justify-between w-4/5 p-1"
      class:even:bg-neutral-200={!isFavourite}
      class:odd:bg-neutral-500={!isFavourite}
      class:odd:text-white={!isFavourite}
      class:bg-amber-500={isFavourite}
    >
      <div class="flex gap-2">
        <div>{index + 1}.</div>
        <div>{name}</div>
      </div>
      <div>{killer[1]}</div>
    </div>
  {/each}
</div>
