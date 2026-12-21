<!-- 
are these the worlds most easiest valid code
lets find out

there are like 5 different snackbars but
these are the ones that important

types     | purpose                        |  to rust code
----------------------------------------------------------
default   -> the default                   -> debug
error     -> use when somethign went wrong -> err
primary   -> success                       -> success
secondary -> info                          -> info
tertiary  -> warning                       -> warning

-->

<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";

    // active: boolean
    // type: string
    // message: string
    let { sbvar = $bindable() } = $props()

    $effect(() => {
        if (sbvar.active) {
            switch (sbvar.type) {
                case "error":
                    invoke("error", { msg: sbvar.message }); break
                case "primary":
                    invoke("success", { msg: sbvar.message }); break
                case "secondary":
                    invoke("info", { msg: sbvar.message }); break
                case "tertiary":
                    invoke("warning", { msg: sbvar.message }); break
                default:
                    invoke("debug", { msg: sbvar.message }); break
            }

            setTimeout(() => {
                sbvar.active = false;
            }, 5000)
        }
    })
</script>

<div
    class="snackbar {sbvar.type}"
    class:active={sbvar.active}
    onclick={() => sbvar.active = false}
>
    <div class="max">{sbvar.message}</div>
</div>