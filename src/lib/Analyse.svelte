<script lang="ts">
  import type { ReplayFile } from "$lib/types";
  import type { ReplayElimination } from "replay-reader";

  import { browser } from "$app/env";
  import AreaChart from "./AreaChart.svelte";

  export let replay: ReplayFile;
  $: finishes = replay.eliminations.filter((k) => !k.knocked)
  
  const highligtIds = [
    "64eeaa893eff4e04a144094565963d79", // Tim
    "b09412d0410944a8a9d7ca3d45f34075", // Peter Shaw de
    "8bdc9a6b5f694384af140c5a7a264d6e", // nosferatu666xx
    "6f046a57f89a4ba59164177cda808f9d", // Jan
    "95a543e772fc4a4f8cdb6b3702bf67a5", // MistaVegas
  ];

  const isStreamer = (player: ReplayElimination["eliminator"]) => {
    return (
      player.name.toLowerCase().includes("ttv") ||
      player.name.toLowerCase().includes("twitch")
    );
  };

  const isHighlight = (player) => {
    return highligtIds.includes(player.id);
  };
</script>

<h1 class="text-2xl text-center font-extrabold">Replay analyse</h1>
<section class="pb-2 text-center">
  <h2 class="text-xl font-bold">Match stats:</h2>
  <p>Accuracy: {Math.round(replay.matchStats.accuracy * 1000) / 10}%</p>
  <p>Assists: {replay.matchStats.assists}</p>
  <p>Eliminations: {replay.matchStats.eliminations}</p>
  <p>WeaponDamage: {replay.matchStats.weaponDamage}</p>
  <p>OtherDamage: {replay.matchStats.otherDamage}</p>
  <p>Revives: {replay.matchStats.revives}</p>
  <p>DamageTaken: {replay.matchStats.damageTaken}</p>
  <p>DamageToStructures: {replay.matchStats.damageToStructures}</p>
  <p>MaterialsGathered: {replay.matchStats.materialsGathered}</p>
  <p>MaterialsUsed: {replay.matchStats.materialsUsed}</p>
</section>

<section class="pb-2 text-center">
  <h2 class="text-xl font-bold">Match stats:</h2>
  <p>Total players: {replay.teamMatchStats.totalPlayers}</p>
  <p>Position: {replay.teamMatchStats.position}</p>
  <p>
    Players left: {Math.max(
      0,
      replay.teamMatchStats.totalPlayers -
        replay.eliminations.filter((e) => !e.knocked).length
    )}
  </p>
</section>

<section class="pb-2">
  {#if browser && replay}
    <AreaChart {finishes} />
  {/if}
</section>

<section class="flex flex-col justify-center">
  <h2 class="text-xl text-center mb-2 font-bold">Killfeed:</h2>
  {#if replay}
    <div class="flex flex-col gap-2 text-center max-w-lg self-center">
      {#each finishes as elim}
        <div class="grid grid-flow-col grid-cols-7 gap-2">
          <a
            href={`https://fortnitetracker.com/profile/search?q=${elim.eliminator.name}`}
            target="_tab"
            aria-label={elim.eliminator.id}
            class="text-white font-bold p-2 col-span-3"
            class:bg-green-500={!isHighlight(elim.eliminator) &&
              !isStreamer(elim.eliminator) &&
              !elim.eliminator.isBot}
            class:bg-amber-500={isHighlight(elim.eliminator)}
            class:bg-purple-500={isStreamer(elim.eliminator)}
            class:bg-gray-500={elim.eliminator.isBot}
            >{elim.eliminator.name ? elim.eliminator.name : elim.eliminator.id}
            {#if elim.eliminator.isBot}(Bot){/if}</a
          >
          <span class="col-span-1 font-bold">killed</span>
          <a
            href={`https://fortnitetracker.com/profile/search?q=${elim.eliminated.name}`}
            target="_tab"
            aria-label={elim.eliminated.id}
            class="text-white font-bold p-2 col-span-3"
            class:bg-red-500={!isHighlight(elim.eliminated) &&
              !isStreamer(elim.eliminated) &&
              !elim.eliminated.isBot}
            class:bg-amber-500={isHighlight(elim.eliminated)}
            class:bg-purple-500={isStreamer(elim.eliminated)}
            class:bg-gray-500={elim.eliminated.isBot}
          >
            {elim.eliminated.name ? elim.eliminated.name : elim.eliminated.id}
            {#if elim.eliminated.isBot}(Bot){/if}
          </a>
        </div>
      {/each}
    </div>
  {/if}
</section>
