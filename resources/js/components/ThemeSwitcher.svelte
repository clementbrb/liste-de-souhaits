<script lang="ts">
    import { onMount } from 'svelte';

    type Theme = 'system' | 'light' | 'dark';

    const order: Theme[] = ['system', 'light', 'dark'];
    const labels: Record<Theme, string> = { system: 'Système', light: 'Clair', dark: 'Foncé' };

    let theme = $state<Theme>('system');
    let inputEl: HTMLInputElement;

    onMount(() => {
        theme = (localStorage.getItem('theme') as Theme | null) ?? 'system';
    });

    // État indéterminé de la checkbox = mode "system" (troisième icône du swap).
    $effect(() => {
        inputEl.indeterminate = theme === 'system';
    });

    function cycle(e: Event) {
        e.preventDefault();

        const next = order[(order.indexOf(theme) + 1) % order.length];
        theme = next;
        localStorage.setItem('theme', next);

        if (next === 'system') {
            // Sans data-theme, daisyUI applique 'noel' ou 'noel-dark' selon prefers-color-scheme.
            document.documentElement.removeAttribute('data-theme');
        } else {
            document.documentElement.dataset.theme = next === 'dark' ? 'noel-dark' : 'noel';
        }
    }
</script>

<!-- Theme controller façon daisyUI (swap) : system = état indéterminé, light = décoché, dark = coché. -->
<label class="btn btn-circle btn-ghost btn-sm swap swap-rotate" aria-label="Changer de thème" title="Thème : {labels[theme]}">
    <input
        bind:this={inputEl}
        type="checkbox"
        class="theme-controller"
        value="noel-dark"
        checked={theme === 'dark'}
        onclick={cycle}
    />
    <!-- system -->
    <svg class="swap-indeterminate h-5 w-5 fill-current" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 4h16a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-6v2h2a1 1 0 1 1 0 2H8a1 1 0 1 1 0-2h2v-2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Zm0 2v9h16V6H4Z" />
    </svg>
    <!-- light -->
    <svg class="swap-off h-5 w-5 fill-current" viewBox="0 0 24 24" aria-hidden="true">
        <path
            d="M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8Zm0-14 1.2 2.8h-2.4L12 2Zm0 20 1.2-2.8h-2.4L12 22ZM2 12l2.8-1.2v2.4L2 12Zm20 0-2.8-1.2v2.4L22 12ZM4.9 4.9l2 2-1.4 1.4-2-2 1.4-1.4Zm14.2 14.2 2 2-1.4 1.4-2-2 1.4-1.4ZM4.9 19.1l2-2 1.4 1.4-2 2-1.4-1.4Zm14.2-14.2 2-2 1.4 1.4-2 2-1.4-1.4Z"
        />
    </svg>
    <!-- dark -->
    <svg class="swap-on h-5 w-5 fill-current" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8Z" />
    </svg>
</label>
