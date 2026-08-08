<script lang="ts">
    import type { Slider } from "$lib/wallpaper/properties";

  let { settings }: {
    settings: Slider
  } = $props()
</script>

<main>
  {settings.text} <input type="range" min={settings.min} max={settings.max}
    bind:value={settings.value} step={settings.step} />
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
    appearance: none;
    display: block;
    height: 20px;
    background: #1e1e2e;
    cursor: pointer;
  }

  input::-webkit-slider-runnable-track {
    height: 6px;
    background: #7f849c;
  }

  input::-webkit-slider-thumb {
    appearance: none;
    height: 27px;
    width: 8px;
    background: #74c7ec;
    transform: translateY(-9.5px);
  }
</style>