<script lang="ts">
    import { instanceState } from "$lib/instance.svelte";
    import { getWord } from "$lib/localization";
    import { invoke } from "@tauri-apps/api/core";
    import { getContext } from "svelte";

    let { thisVar = $bindable() } = $props()
    const terminalDialog: any = getContext('terminal')

    async function closeApp(pid: number) {
        // @Terminal.svelte - for ref.
        try {
            await invoke("kill_app", { pid })
        } catch(e) {
            Logger({ active: true, show: true, type: "error", message: `Error Killing app: ${e}` });
        }
    }

    function openTerminalPopup(pid: number, sanitized: string, appName: string, appIconURL: string) {
        /*
         * This function opens up the terminal by closing the
         * popup, and then calling it through `getContext('terminal')`
         * with the requred variables to pass.
         */
        thisVar.open = false;
        terminalDialog({
            open: true,
            pid,
            sanitized,
            appName,
            appIconURL
        })
    }
</script>

<div class="overlay" class:active={thisVar.open} onclick={() => thisVar.open = false}></div>
<dialog class:active={thisVar.open} style="width: 48rem;">
    <h3>{#await getWord("topbar.active_terminal.submenu.title") then word}{@html word}{/await}</h3>
    <span>{#await getWord("topbar.active_terminal.submenu.description") then word}{@html word}{/await}</span>
    <hr class="medium"/>

    {#each instanceState.instances as is}
        <article style="display: flex; align-items: center; justify-content: space-between;">
            <div style="display: flex; align-items: center; gap: 0.4rem;">
                <img src={is.icon} alt={is.name} style="width: 85px; object-fit: cover; border-radius: 8px;"/>
                <div style="display: flex; flex-direction: column; gap: 0.2rem;">
                    <span style="font-size: 1.4rem; font-weight: bold;">{is.name}</span>
                    <span style="opacity: 0.5;">Listening: {is.sanitized} <br/> PID: {is.pid}</span>
                </div>
            </div>
            <div style="display: flex; flex-direction: column; gap: 0.2rem;">
                <button class="tertiary" onclick={() => closeApp(is.pid)}>
                    <i>stop_circle</i>
                </button>
                <button onclick={() => openTerminalPopup(is.pid, is.sanitized, is.name, is.icon)}>
                    <i>terminal</i>
                </button>
            </div>
        </article>
    {:else}
        <span style="opacity: 0.5;">{#await getWord("global.not_found") then word}{@html word.replace("{type}", "Active terminals")}{/await}</span>
    {/each}
</dialog>