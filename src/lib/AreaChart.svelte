<script lang="ts">
  import { scaleLinear } from "d3-scale";
  import type { ReplayElimination } from "replay-reader";

  export let finishes: ReplayElimination[];
  const points = finishes.map((e, i) => ({ y: i, x: e.timestamp }));

  const yTicks = [
    0,
    finishes.length / 4,
    finishes.length / 2,
    finishes.length / 4 + finishes.length / 2,
    finishes.length,
  ];
  const lastFinish = finishes[finishes.length - 1].timestamp;
  const xTicks = [
    finishes[0].timestamp,
    lastFinish / 4,
    lastFinish / 2,
    lastFinish / 4 + lastFinish / 2,
    lastFinish,
  ];

  const padding = { top: 20, right: 15, bottom: 20, left: 25 };

  let width = 500;
  let height = 200;

  $: xScale = scaleLinear()
    .domain([minX, maxX])
    .range([padding.left, width - padding.right]);

  $: yScale = scaleLinear()
    .domain([Math.min.apply(null, yTicks), Math.max.apply(null, yTicks)])
    .range([height - padding.bottom, padding.top]);

  $: minX = points[0].x;
  $: maxX = points[points.length - 1].x;
  $: path = `M${points.map((p) => `${xScale(p.x)},${yScale(p.y)}`).join("L")}`;

  function formatMobile(tick) {
    return "'" + tick.toString().slice(-2);
  }
</script>

<style>
  .chart,
  h2,
  p {
    width: 100%;
    max-width: 80vw;
    margin-left: auto;
    margin-right: auto;
  }

  svg {
    position: relative;
    width: 100%;
    height: 400px;
    overflow: visible;
  }

  .tick {
    font-size: 0.725em;
    font-weight: 200;
  }

  .tick line {
    stroke: #aaa;
    stroke-dasharray: 2;
  }

  .tick text {
    fill: #666;
    text-anchor: start;
  }

  .tick.tick-0 line {
    stroke-dasharray: 0;
  }

  .x-axis .tick text {
    text-anchor: middle;
  }

  .path-line {
    fill: none;
    stroke: rgb(0, 100, 100);
    stroke-linejoin: round;
    stroke-linecap: round;
    stroke-width: 2;
  }
</style>

<div class="chart" bind:clientWidth={width} bind:clientHeight={height}>
  <svg>
    <!-- y axis -->
    <g class="axis y-axis" transform="translate(0, {padding.top})">
      {#each yTicks as tick}
        <g
          class="tick tick-{tick}"
          transform="translate(0, {yScale(tick) - padding.bottom})"
        >
          <line x2="100%" />
          <text y="-4">{tick} {tick === 8 ? " million sq km" : ""}</text>
        </g>
      {/each}
    </g>

    <!-- x axis -->
    <g class="axis x-axis">
      {#each xTicks as tick}
        <g
          class="tick tick-{tick}"
          transform="translate({xScale(tick)},{height})"
        >
          <line y1="-{height}" y2="-{padding.bottom}" x1="0" x2="0" />
          <text y="-2">{width > 380 ? tick : formatMobile(tick)}</text>
        </g>
      {/each}
    </g>

    <!-- data -->
    <path class="path-line" d={path} />
  </svg>
</div>
