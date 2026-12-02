<script lang="ts">
    import { onMount } from 'svelte';

    type Theme = 'system' | 'light' | 'dark';

    const themes: { value: Theme; label: string }[] = [
        { value: 'system', label: 'Système' },
        { value: 'light', label: 'Clair' },
        { value: 'dark', label: 'Foncé' },
    ];

    let theme = $state<Theme>('system');

    onMount(() => {
        theme = (localStorage.getItem('theme') as Theme | null) ?? 'system';
    });

    function set(next: Theme) {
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

<div class="join" role="group" aria-label="Thème d'affichage">
    {#each themes as option (option.value)}
        <button
            type="button"
            class="btn btn-sm join-item"
            class:btn-active={theme === option.value}
            aria-pressed={theme === option.value}
            onclick={() => set(option.value)}
        >
            {option.label}
        </button>
    {/each}
</div>
