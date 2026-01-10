<script lang="ts">
  interface Props {
    searchQuery: string;
    searchById?: boolean;
    events?: boolean;
    children?: import('svelte').Snippet;
  }

  let {
    searchQuery,
    searchById = false,
    events = false,
    children
  }: Props = $props();
</script>

{#if !events}
  <a
    href={`https://fortnitetracker.com/profile/search?q=${searchQuery}${
      searchById ? "&acctid=1" : ""
    }`}
    target="_tab">{@render children?.()}</a
  >
{:else}
  <a
    href={`https://fortnitetracker.com/profile/all/${searchQuery}/events`}
    target="_tab">{@render children?.()}</a
  >
{/if}
