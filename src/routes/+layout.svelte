<script lang="ts">
  import '../app.css';
  import { onMount } from 'svelte';
  import AppShell from '$lib/components/AppShell.svelte';
  import Toast from '$lib/components/Toast.svelte';
  import { theme } from '$lib/stores/theme';

  onMount(() => {
    theme.apply($theme);
  });
</script>

<AppShell>
  <slot />
</AppShell>
<Toast />
