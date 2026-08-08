<script lang="ts">
  import type { Boolean } from "$lib/wallpaper/properties";

  let { settings }: {
    settings: Boolean 
  } = $props()
</script>

<main>
  {settings.text} <input type="checkbox" bind:checked={settings.value}/>
</main>

<style>
  main {
    color: #cdd6f4;
    text-align: left;
    display: flex;
    justify-content: space-between;
    margin-left: 10px;
    margin-bottom: 15px;
    font-size: 14px;
  }

  input {
    display: block;
    width: 20px;
    height: 20px;
  }
</style>