<script lang="ts">
  export let searchQuery: string;
  export let searchById = false;
</script>

<a
  href={`https://fortnitetracker.com/profile/search?q=${searchQuery}${
    searchById ? "&acctid=1" : ""
  }`}
  target="_tab"><slot /></a
>
