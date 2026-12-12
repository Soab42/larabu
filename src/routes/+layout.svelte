<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import AppShell from '$lib/components/AppShell.svelte';
  import Toast from '$lib/components/Toast.svelte';
  import { theme } from '$lib/stores/theme';

  let { children } = $props();

  onMount(() => {
    theme.apply($theme);
  });
</script>

<AppShell>
  {@render children()}
</AppShell>
<Toast />
