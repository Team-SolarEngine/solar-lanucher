<script lang="ts">
    import StartExtra from "./StartExtra.svelte";
    import { marked } from "marked";
    import { invoke } from "@tauri-apps/api/core";
    import { imageSrc } from "$lib/sys";
    import Sections from "./Misc/Sections.svelte";
    import { fly } from "svelte/transition";
    import { cubicInOut } from "svelte/easing";
    import { getWord } from "$lib/localization";
    import { loadSetting } from "$lib/settings";
    import { getContext } from "svelte";

    let {
        bannerUrl = "",
        logoUrl = "",
        description = "",
        name = "",
        executeCommand = "",
        workingDirectory = "",
        index = -1,
        onDelete = () => {},
    } = $props();

    let oneOfTwo = $state(true);
    let readme = $state("");
    let changelog = $state("");
    let openDescription = $state(false);

    let splash = $state("");
    let solarLauncherTitle = $state("Solar Launcher")
    const localInstance: any = getContext("localInstance")

    const flyIn = { y: -20, duration: 300, easing: cubicInOut };
    const flyOut = { y: 20, duration: 300, easing: cubicInOut };

    async function loadMarkdowns() {
        /*
         * This function loads the README and Changelog markdown
         * from the app's working directory so they can be shown.
         */
        try { readme = await invoke("get_file_content", { path: `${workingDirectory}/README.md` }); }
        catch { readme = ""; }
        try { changelog = await invoke("get_file_content", { path: `${workingDirectory}/Changelog.md` }); }
        catch { changelog = ""; }
    }

    async function getSplashes() {
        try {
            const response = await fetch("./misc/splash.txt");
            const text = await response.text();

            const splashes = text
                .split(/\r?\n/)
                .map((line) => line.trim())
                .filter(Boolean);
            splash = splashes[Math.floor(Math.random() * splashes.length)];

            if (!await loadSetting("disableSounds") && !name) {
                // these don't need a logger, so these can just be skipped, lol!
                switch(splash) {
                    case "jarona!":
                        setTimeout(() => {
                            new Audio('/sounds/jarona.mp3').play().catch(console.error);
                        }, 500);
                        break;
                    case "ja-orange!":
                        setTimeout(() => {
                            new Audio('/sounds/ja-orange.mp3').play().catch(console.error);
                        }, 500);
                        break;
                }
            }
        } catch (e) {
            splash = "Well, something went wrong I guess.";
        }
    }

    function truncateString(str: string) {
        const maxLength = 250;
        return str.length > maxLength ? str.slice(0, maxLength).trimEnd() + '...' : str;
    }

    function callEdit() {
        localInstance({
            open: true,
            bannerURL: bannerUrl,
            appIconURL: logoUrl,
            appDescription: description,
            appName: name,
            appPath: executeCommand,
            appWorkingDirectory: workingDirectory,
            editing: true,
            editIndex: index,
        })
    }

    $effect(() => {
        if (name) loadMarkdowns();
        getSplashes();
        if (Math.random() <= 0.1) solarLauncherTitle = "Solar Lanucher";
    });
</script>

<!--
okay real shit talk;
  the reason why there's two in:fly and out:fly between main
  and div is because when switching to a empty state and
  non-empty state dosen't actually animate. so the best way
  to fix this is to have duplicate arguments.
-->
<main in:fly={flyIn} out:fly={flyOut} style="height: 100%;">
{#key name}
<div in:fly={flyIn} out:fly={flyOut} style="position: relative; height: 100%;">
    {#if name}
        <div style="width: 100%; height: 100%; overflow-y: auto; position: absolute; overflow-x: hidden;">
            {#if bannerUrl}
                <img src={imageSrc(bannerUrl)} alt={name} style="width: 100%; height: 200px; object-fit: cover; border-radius: 20px;" />
            {:else if !bannerUrl && !readme && !changelog}
                <div style="height: 35%;"></div>
            {/if}
            <div style="padding: 1rem;">
                <div class="row">
                    <img src={imageSrc(logoUrl)} alt={name} style="width: 128px; height: 128px; border-radius: 20px;" />
                    <div style="flex: 1; min-width: 0;">
                        <h2>{name}</h2>
                        {#if readme || changelog}
                        <span class="_desc_MC _breakword" onclick={() => openDescription = true}>
                            {@html truncateString(description)}
                        </span>
                        {/if}
                    </div>
                </div>
            </div>
    
            <div style="display: flex; margin-left: 30px;">
                <StartExtra
                    workingDirectory={workingDirectory}
                    executeCommand={executeCommand}
                    appName={name}
                    appIconURL={logoUrl}
                    stretch={true}
                    index={index}
                    onEdit={callEdit}
                    onDeleted={onDelete}
                />
            </div>
    
            <Sections workingDirectory={workingDirectory} />
    
            {#if readme || changelog}
                <!-- <div style="display: flex; gap: 0.5rem;">
                    <span style="display: none;">fixes the first child being taller yeah yeah whatever</span>
                    {#if readme}
                        <article style="flex: 1; height: 25rem; overflow-y: auto;">
                            <div>
                                <h6 style="font-weight: bold;">README.md</h6>
                                <hr class="medium" />
                            </div>
                            {@html marked(readme)}
                        </article>
                    {/if}
    
                    {#if changelog}
                        <article style="flex: 1; height: 25rem; overflow-y: auto;">
                            <div>
                                <h6 style="font-weight: bold;">Changelog.md</h6>
                                <hr class="medium" />
                            </div>
                            {@html marked(changelog)}
                        </article>
                    {/if}
                </div> -->
    
                <div style="margin-top: 8px;">
                    <div class="tabs">
                        <a class:active={oneOfTwo} onclick={() => oneOfTwo = true}>
                            <i>book</i>
                            <span>README</span>
                        </a>
                        <a class:active={!oneOfTwo} onclick={() => oneOfTwo = false}>
                            <i>change_circle</i>
                            <span>Changelog</span>
                        </a>
                    </div>
                    <div class="page padding _breakword" class:active={oneOfTwo}>
                        {#if readme} {@html marked(readme)} {:else} <p style="opacity: 0.5;">{#await getWord("global.not_found") then word}{word.replace("{type}", "README.md")}{/await}</p> {/if}
                    </div>
                    <div class="page padding _breakword" class:active={!oneOfTwo}>
                        {#if changelog} {@html marked(changelog)} {:else} <p style="opacity: 0.5;">{#await getWord("global.not_found") then word}{word.replace("{type}", "Changelog.md")}{/await}</p> {/if}
                    </div>
                </div>
            {:else}
                <article>
                    <span style="overflow-wrap: break-word; word-break: break-word; display: inline-block;">
                        {#if description}
                            {@html description}
                        {:else}
                            <p style="opacity: 0.5;">{#await getWord("global.not_found") then word}{word.replace("{type}", "Description")}{/await}</p>
                        {/if}
                    </span>
                </article>
            {/if}
    
            <div style="margin-bottom: 8px;"></div>
        </div>
    {:else}
        <div style="position: absolute; text-align: center; height: 100dvh; width: 100%; display: flex; flex-direction: column; justify-content: center; align-items: center;">
            <!--
                so for some reason, splashText only renders when
                it's a nested div. probably because of the
                overwhelming syles lmao!!
            -->
            <div>
                <img src="images/Solar Icon.png" alt="Solar Launcher" style="width: 128px; height: 128px;" />
                <h3>{solarLauncherTitle}</h3>
                <span>{#await getWord("main_screen.empty_screen.header") then word}{@html word}{/await}</span>
                <span class="_splashText">{splash}</span>
            </div>
        </div>
    {/if}
</div>
{/key}
</main>

<div class="overlay" class:active={openDescription} onclick={() => openDescription = false}></div>
<dialog class:active={openDescription}>
    {@html description}
</dialog>

<style>
    ._splashText {
        position: absolute;
        left: -500px;
        right: -50rem;
        bottom: -1rem;
        rotate: -4deg;
        color: yellow;
        animation: scaleInOut 1.5s ease-in-out infinite alternate;
        text-align: center;
    }

    ._desc_MC {
        font-size: 0.8rem;
        opacity: 50%;
        border-radius: 8px;

        :global(h1, h2, h3, h4, h5, h6) {
            font-size: 1.2rem;
            font-weight: bold;
        }

        transition: all 0.1s ease-in-out;
        &:hover {
            cursor: pointer;
            background-color: rgba(255, 255, 255, 0.025);
            padding: 4px;
            opacity: 75%;
        }
    }

    ._breakword {
        overflow-wrap: break-word;
        word-break: break-word;
        display: inline-block;
    }

    @keyframes scaleInOut {
        0% { transform: scale(0.85); }
        50% { transform: scale(1); }
        100% { transform: scale(0.85); }
    }
</style>
