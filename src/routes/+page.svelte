<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onOpenUrl, getCurrent } from "@tauri-apps/plugin-deep-link";
    import { imageSrc } from "$lib/sys";
    import { getContext, onMount } from "svelte";
    import "beercss";
    import "material-dynamic-colors";
    import { getWord } from "$lib/localization";
    import { loadSetting, saveSetting } from "$lib/settings";
    import { setContext } from "svelte";

    import Sidebar from '../components/Sidebar.svelte';
    import PromptForNew from '../components/Popup/PromptForNew.svelte';
    import MainContent from "../components/MainContent.svelte";
    import DragAndDrop from "../components/Misc/DragAndDrop.svelte";
    import ErrorPopup from '../components/Popup/Error.svelte';
    import SysTopbar from '../components/Misc/SysTopbar.svelte';

    import Local from "../components/Popup/AddNew/Local.svelte";
    import Download from "../components/Popup/AddNew/Download.svelte";
    import GameBananaMod from "../components/Popup/GameBananaMod.svelte";
    import FirstTimePopup from "../components/Popup/FirstTimePopup.svelte";
    import { loadApps, type AppData } from "$lib/apps";
    import { playSound } from "$lib/sounds";
    import Terminal from "../components/Misc/Terminal.svelte";
    import SelectTerminal from "../components/Misc/SelectTerminal.svelte";
    import Log from "../components/Misc/Log.svelte";

    let apps = $state<AppData[]>([]);

    let promptForNew = $state(false);
    let modalNew = $state(false);
    let modalDownload = $state(false);
    let modalForFirstTime = $state(false);

    let modalEdit = $state(false);
    let editingApp = $state<AppData | null>(null);
    let editIndex = $state(-1);
    let selectedIndex = $state(-1);

    let showPet = $state(false);
    let petIconUrl = $state("images/sussy.png");

    let modalGameBanana = $state(false);
    let gameBananaModId = $state(0);
    let newAppPrefill = $state({});

    let errorDat = $state({
        open: false,
        action: '',
        supposed_to_happen: '',
        why_it_failed: '',
        logs: '',
        extra_info: ''
    });
    setContext('errorReport', (dat: any) => { errorDat = dat })

    let localInstanceDat = $state({
        open: false,
        appName: '',
        appIconURL: '',
        appPath: '',
        appWorkingDirectory: '',
        appDescription: '',
        bannerURL: '',
        editing: false,
        editIndex: 0,
    });
    setContext('localInstance', (dat: any) => { localInstanceDat = dat })

    let downloadEngineDat = $state({
        open: false,
    });
    setContext('downloadEngine', (dat: any) => { downloadEngineDat = dat })

    let terminalMetadata = $state({
        open: false,
        appName: "",
        appWorkingDirectory: "",
        appIconURL: "",
        sanitized: "",
        pid: 0,
    });
    setContext('terminal', (dat: any) => { terminalMetadata = dat })

    let activeTerminalMetadata = $state({
        open: false,
    });
    setContext('activeTerminal', (dat: any) => { activeTerminalMetadata = dat })

    let loggerVar = $state({
        active: false,
        show: true,
        type: "",
        message: ""
    });
    setContext('logger', (dat: any) => { loggerVar = dat })
    const Logger: any = getContext('logger');

    async function handleDeepLink(url: string) {
        /*
         * This function handles a solar-launch:// deep link.
         * It expects links like solar-launch://mods/<id>,
         * then opens the GameBanana mod popup with that id.
         *
         * Arguments:
         *    url: string -> the full deep link url
         */
        try {
            const parsed = new URL(url);
            const path = parsed.pathname.split("/").filter(Boolean);
            if (parsed.protocol === "solar-launch:" && parsed.host === "gb-mods") {
                gameBananaModId = Number(path[0]);
                modalGameBanana = true;
            }
        } catch (e) {
            Logger({
              active: true,
              show: true,
              type: "error",
              message: `Failed to handle deep link: ${e}`
            });
        }
    }

    async function loadSettings() {
        /*
         * This function loads the settings from the backend.
         * It updates the pet and its icon based on what's stored.
         */
        const data = await invoke("get_keys", { collection: "settings" }) as any;
        showPet = data?.addPet === true;
        petIconUrl = data?.petIconUrl || "images/sussy.png";
    }

    function handleEdit(index: number) {
        /*
         * This function prepares the app to be edited.
         * It copies the chosen app into a fresh object,
         * remembers its index, and opens the edit popup.
         *
         * Arguments:
         *    index: number -> the index of the app to edit
         */
        editingApp = { ...apps[index] };
        editIndex = index;
        modalEdit = true;
    }

    async function checkForJson() {
      /*
       * This function checks if a json file exists.
       */
      try {
        const jsonCall = await invoke("check_json_file")

        if (jsonCall) {
          Logger({ active: true, show: false, type: "debug", message: `Continuing..` });
          return true;
        }
        else {
          modalForFirstTime = true;
          return false;
        }
      } catch(e) {
        Logger({
          active: true,
          show: true,
          type: "error",
          message: `Could not check for JSON file. ${e}`
        });
      }
    }

    async function loadInstances() {
        /*
         * This function fetches loadApps from Tauri.
         * If next is identical to app, then don't do a change.
         */
        const next = await loadApps();
        if (JSON.stringify(next) !== JSON.stringify(apps)) {
            apps = next;
        }
    }

    onMount(() => {
        loadInstances();
        checkForJson();

        // listen for deep links while the app is running
        onOpenUrl((urls) => {
            for (const url of urls) handleDeepLink(url);
        });

        // if the app was opened via a deep link, handle it too
        getCurrent().then((urls) => {
            if (urls) for (const url of urls) handleDeepLink(url);
        });

        // to be honest, I don't really know how to refresh
        // every time it's been changed in ../components/Popup/Settings.svelte
        // so this is our workaround
        setInterval(loadSettings, 1000);
    });

    onMount(() => {
        async function sound() { await playSound("click.mp3") }
        window.addEventListener('click', sound);
        window.addEventListener('keydown', sound);
      
        return () => {
            window.removeEventListener('click', sound);
            window.removeEventListener('keydown', sound);
        };
    })

    onMount(async() => {
        // check if the localization key is set to none
        //   if it is: set it to "en" and refresh the web
        //   if not: continue
        if (!await loadSetting("currentLanguage") && await checkForJson()) {
            await saveSetting("currentLanguage", "en");
            window.location.reload();
        }
    })

    $effect(() => {
        loadInstances();
        const interval = setInterval(loadInstances, 1000);
        return () => clearInterval(interval);
    });
</script>

<main class="window">
    <SysTopbar/>
    <div class="main">
        <div class="_sidebarSection">
            <Sidebar {apps} onOpenAdd={() => promptForNew = true} onEdit={handleEdit} onDelete={loadInstances} onSelect={(i) => selectedIndex = i} />
        </div>
    
        <div class="_mainContent">
            {#if selectedIndex >= 0 && apps[selectedIndex]}
                <MainContent
                    name={apps[selectedIndex].name}
                    logoUrl={apps[selectedIndex].icon_url}
                    bannerUrl={apps[selectedIndex].banner_url}
                    description={apps[selectedIndex].description}
                    workingDirectory={apps[selectedIndex].working_directory}
                    executeCommand={apps[selectedIndex].execute_command}
                    index={selectedIndex}
                    onDelete={loadInstances}
                />
            {:else}
                <MainContent />
            {/if}
        </div>
    </div>

    {#if showPet}
        <div class="_funnylol">
            <img width="128" src={imageSrc(petIconUrl)} alt="imposter!!"/>
        </div>
    {/if}
</main>

<PromptForNew bind:promptForNew />
<FirstTimePopup bind:modalForFirstTime />
<DragAndDrop/>
<ErrorPopup bind:errorDat/>
<Terminal bind:terminalMetadata/>
<SelectTerminal bind:thisVar={activeTerminalMetadata}/>
<Log bind:logvar={loggerVar} />

<Local onAppAdded={loadInstances} bind:localInstanceDat/>
<Download bind:downloadEngineDat />
<GameBananaMod bind:modalGameBanana modId={gameBananaModId} />

<style>
    .window {
        display: flex;
        flex-direction: column;
        height: 100dvh;
        width: 100vw;
        margin: 0;
        padding: 0;
        overflow: hidden;
    }

    .main {
        display: flex !important;
        flex-direction: row !important;
        flex: 1;
        min-height: 0;
        overflow: hidden;
        padding: 8px;
    }

    ._mainContent {
        flex: 1;
        min-width: 0;
        height: 100%;
        overflow-y: auto;
    }

    ._funnylol {
        position: absolute;
        scale: 1;
        bottom: 0;
        right: 0;
        transform: translate(-40px, -40px);
        transition: opacity 0.5s;
        img { animation: 1s linear spin infinite; }
        &:hover { opacity: 0.5 }
    }

    @keyframes spin {
        from {
            rotate: 0deg;
        } to {
            rotate: 360deg;
        }
    }
</style>
