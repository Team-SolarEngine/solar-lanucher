<!-- 
are these the worlds most easiest valid code
lets find out
-->

<script lang="ts">
    // active: boolean
    // type: string
    // message: string
    let { sbvar = $bindable() } = $props()

    $effect(() => {
        if (sbvar.active) {
            setTimeout(() => {
                sbvar.active = false;
            }, 5000)
        }
    })
</script>

<div class="snackbar {sbvar.type}" class:active={sbvar.active}>
    {sbvar.message}
</div>