<script lang="ts">
  import type { ReplayFile } from "./types";

  export let replay: ReplayFile;

  $: points = getPoints(replay);

  const getTimeSteps = (replay: ReplayFile) => {
    const nonKnocked = replay.eliminations.filter((k) => !k.knocked);
    return (800 / nonKnocked.reverse()[0].timestamp) * 100 * nonKnocked.length;
  };

  const getPoints = (replay: ReplayFile) => {
    if (!replay) return [];
    const timeSteps = getTimeSteps(replay);
    return replay.eliminations
      .filter((p) => !p.knocked)
      .map(
        (e, i) =>
          `${
            (timeSteps * e.timestamp) /
            (replay.eliminations.filter((k) => !k.knocked).reverse()[0]
              .timestamp /
              50)
          },${replay.teamMatchStats.totalPlayers*2-((replay.teamMatchStats.totalPlayers - i + 1)*2)}`
      );
  };
</script>

<style>
  svg {
    overflow: visible;
    margin: 3em;
  }

  line,
  polyline {
    fill: none;
    stroke: black;
  }

  .x text {
    text-anchor: middle;
  }

  .y text {
    text-anchor: end;
    dominant-baseline: middle;
  }
</style>

<div class="flex justify-center">
  <svg width="800" height="200">
    <!-- x axis -->
    <line x1="0" x2="800" y1="200" y2="200" />
    <g class="x" transform="translate(0,220)">
      <text x="0">Start</text>
      <text x="800">Ende</text>
    </g>

    <!-- y axis -->
    <line x1="0" x2="0" y1="0" y2="200" />
    <g class="y" transform="translate(-10,0)">
      {#each [0,10,20,30,40,50,60,70,80,90,100].map((x) => x * 2) as step}
        <text y={step}>{step / 2}</text>
        <line y1={step} y2={step} x1="0" x2="800" style="stroke:gray;" transform="translate(10,0)"/>
      {/each}
    </g>

    <!-- data -->
    <g>
      <polyline
        style="stroke: #555; stroke-width: 3;"
        points={points.join("\n")}
      />
      {#each points as pointString}
        {@const point = pointString.split(",")}
        <circle cx={point[0]} cy={point[1]} r="3" fill="red" />
      {/each}
    </g>
  </svg>
</div>
