<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { set_wallpaper } from "./wallpaper/wallpaper_handler.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import BooleanElement from "./properties/BooleanElement.svelte";
  import SliderElement from "./properties/SliderElement.svelte";
  import { Boolean, Slider } from "./wallpaper/properties";
  import type { Wallpaper } from "./wallpaper/wallpaper";

  let { wallpaper }: {
    wallpaper: Wallpaper
  } = $props()

  let preview: any = $state()

  $effect(() => {
    if (wallpaper != undefined) {
      console.log(wallpaper.properties)
      preview = convertFileSrc(wallpaper.preview)
    }
  })

  async function click() {
    let properties: string[] = [];

    properties.push("--volume " + wallpaper.settings[0].value)
    if (!wallpaper.settings[1].value) properties.push("--noautomute")
    if (!wallpaper.settings[2].value) properties.push("--no-audio-processing")

    console.log(properties)

    await set_wallpaper(wallpaper.id.toString(), properties)
  }

  function open_workshop() {
    openUrl(`https://steamcommunity.com/sharedfiles/filedetails/?id=${wallpaper.id}`)
  }

</script>

<main>
  {#if wallpaper !== undefined}
    <img src={preview} alt="sadge" />
    <a href="#top" id="title" onclick={open_workshop}>{wallpaper.title}</a>
    <div class="section">
      <p>Settings</p>
      <span class="line_break"></span>
    </div>
    {#each wallpaper.settings as settings}
      {#if settings instanceof Boolean}
        <BooleanElement {settings} />
      {:else if settings instanceof Slider}
        <SliderElement {settings} />
      {/if}
    {/each}
    <button onclick={click}>
      Apply
    </button>
  {/if}
</main>

<style>
  main {
    grid-area: c;
    width: 27vw;
    height: 100vh;
  }

  img {
    width: 15vw;
    height: 15vw;
    margin: auto;
    display: block;
    margin-bottom: 10px;
  }

  button {
    position: absolute;
    background-color: #74c7ec;
    border: none;
    width: 15em;
    height: 3em;
    bottom: 10px;
    right: 10px;
  }

  button:active {
    background-color: #89b4fa;
  }

  p {
    color: #cdd6f4;
  }

  .section {
    display: flex;
    align-items: center;
  }

  .section > p {
    margin-right: 7px;
    margin-left: 10px;
  }

  .line_break {
    height: 1px;
    width: 100%;
    background: #cba6f7;
  }

  #title {
    display: block;
    text-align: center;
    color: #89b4fa;
    margin-bottom: 15px;
  }
</style>
