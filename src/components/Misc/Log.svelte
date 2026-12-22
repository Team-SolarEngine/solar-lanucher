<!-- 
are these the worlds most easiest valid code
lets find out

there are like 5 different snackbars but
these are the ones that important

types   | purpose                        |  style
----------------------------------------------------------
debug   -> the default                   -> 
err     -> use when somethign went wrong -> error
success -> success                       -> primary
info    -> info                          -> secondary
warning -> warning                       -> tertiary

-->

<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";

    // active: boolean
    // show: boolean <- main reason why this is added because of silent logging
    // type: string
    // message: string
    let { logvar = $bindable() } = $props()
    let classForStyle = $state("")

    $effect(() => {
        if (logvar.active) {
          if (!logvar.show) logvar.active = false;

          switch (logvar.type) {
                case "error":
                    classForStyle = "error"
                    invoke("error", { msg: logvar.message }); break
                case "success":
                    classForStyle = "primary"
                    invoke("success", { msg: logvar.message }); break
                case "info":
                    classForStyle = "secondary"
                    invoke("info", { msg: logvar.message }); break
                case "warning":
                    classForStyle = "tertiary"
                    invoke("warning", { msg: logvar.message }); break
                default:
                    classForStyle = ""
                    invoke("debug", { msg: logvar.message }); break
            }

            setTimeout(() => {
                logvar.active = false;
            }, 5000)
        }
    })
</script>

<div
    class="snackbar {logvar.type}"
    class:active={logvar.active}
    onclick={() => logvar.active = false}
>
    <div class="max">{logvar.message}</div>
</div>